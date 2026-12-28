import { once } from 'node:events';

import { Client } from '@modelcontextprotocol/client';
import { StdioClientTransport } from '@modelcontextprotocol/client/stdio';
import { describe, expect, it } from 'vitest';

import { run, start, type Version, versions } from './commands.js';

describe.concurrent('the Rust and Node command lines give the same', () => {
  it.each<{ args: string[]; stdin?: string; code: number; shows: string }>([
    { args: ['greet'], code: 0, shows: 'Hello, world!' },
    { args: ['greet', 'Zoë 🦀'], code: 0, shows: 'Hello, Zoë 🦀!' },
    { args: ['greet', ' '], code: 1, shows: 'error: name must not be blank' },
    {
      args: ['greet-many', '--pause-ms', '1'],
      stdin: 'Ada\nBo\n',
      code: 0,
      shows: 'Hello, Ada!\nHello, Bo!\n',
    },
    { args: ['count-letters', 'Ada L'], code: 0, shows: 'letters: 4' },
    {
      args: ['greet-many', 'Ada', 'Bo', '--pause-ms', '1', '--format', 'toon'],
      code: 0,
      shows: 'greetings[2]{name,message}:\n  Ada,"Hello, Ada!"',
    },
    {
      args: ['greet', ' ', '--format', 'toon'],
      code: 1,
      shows: 'code: blank_name',
    },
    { args: ['--help'], code: 0, shows: 'Usage: hello-rust' },
    { args: ['--nope'], code: 2, shows: "unexpected argument '--nope'" },
  ])('result for $args', async ({ args, stdin, code, shows }) => {
    const [rust, node] = await Promise.all([
      run([...versions.Rust, ...args], stdin),
      run([...versions.Node, ...args], stdin),
    ]);
    expect(node).toEqual(rust);
    expect(rust.code).toBe(code);
    expect(rust.stdout + rust.stderr).toContain(shows);
  });
});

describe.concurrent.each(Object.keys(versions) as Version[])(
  'the %s command line',
  (version) => {
    const command = versions[version];
    const pipe = (script: string) =>
      run(['bash', '-o', 'pipefail', '-c', script, 'bash', ...command]);

    it('gives jq exactly one document, and nothing on stderr', async () => {
      const result = await pipe(
        '"$@" greet-many Ada Bo --pause-ms 1 --format json | jq -c --slurp "[length, .[0].greetings[].message]"',
      );
      expect(result).toEqual({
        code: 0,
        signal: null,
        stdout: '[1,"Hello, Ada!","Hello, Bo!"]\n',
        stderr: '',
      });
    });

    it('gives jq one error document, and a failing exit code', async () => {
      const result = await pipe(
        '"$@" greet " " --format json | jq -r .error.code',
      );
      expect(result).toMatchObject({ code: 1, stdout: 'blank_name\n' });
    });

    // `script` gives the command a terminal. Its options differ on macOS.
    it.runIf(process.platform === 'linux')(
      'shows live progress and colour in a terminal',
      async () => {
        const line = [...command, 'greet-many', 'Ada', 'Bo']
          .map((word) => `'${word}'`)
          .join(' ');
        const { stdout } = await run(
          `env -u NO_COLOR TERM=xterm-256color script -qec`
            .split(' ')
            .concat(line, '/dev/null'),
        );
        expect(stdout).toContain('Greeting Ada (0/2)');
        expect(stdout).toContain('Greeting Bo (1/2)');
        expect(stdout).toContain('\u001b[1mHello, Bo!');
        // It redraws a line, and never switches to a full screen.
        expect(stdout).not.toContain('\u001b[?1049h');
      },
    );

    it('is stopped by Control-C while it waits for input', async () => {
      const child = start([...command, 'mcp']);
      child.stdin.write(
        '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}\n',
      );
      await once(child.stdout, 'data'); // an answer, so it is running
      child.kill('SIGINT');
      expect(await once(child, 'close')).toEqual([null, 'SIGINT']);
    });

    it('serves MCP to the official client over stdio', async () => {
      const [file = '', ...args] = command;
      const client = new Client({ name: 'test', version: '0' });
      await client.connect(
        new StdioClientTransport({ command: file, args: [...args, 'mcp'] }),
      );
      try {
        const { tools } = await client.listTools();
        expect(tools.map((tool) => tool.name)).toEqual(['greet']);
        expect(
          await client.callTool({ name: 'greet', arguments: { name: 'Ada' } }),
        ).toMatchObject({
          structuredContent: { name: 'Ada', message: 'Hello, Ada!' },
        });
        expect(
          await client.callTool({ name: 'greet', arguments: { name: ' ' } }),
        ).toMatchObject({ isError: true });
      } finally {
        await client.close();
      }
    });
  },
);
