// Installs the packed npm packages the way a user would, then uses them while
// watching every program that gets started. It fails if anything other than Node
// and the system's shell runs: on a locked-down computer, a separate native
// executable would be blocked.
//
// Linux records with strace. macOS refuses with sandbox-exec, which is close to
// what an allowlisting tool such as Santa does.
import { spawnSync } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';

const root = join(import.meta.dirname, '..');
const tarballs = join(root, 'artifacts/npm');
const node = realpathSync(process.execPath);
const work = realpathSync(mkdtempSync(join(tmpdir(), 'check-package-')));
const SHELLS = ['/bin/sh', '/bin/bash', '/usr/bin/env'];

const npmCli = [
  join(dirname(node), '../lib/node_modules/npm/bin'),
  join(dirname(node), '../share/nodejs/npm/bin'),
].find((dir) => existsSync(join(dir, 'npm-cli.js')));
if (!npmCli) throw new Error(`Can't find npm next to ${node}`);
const npm = join(npmCli, 'npm-cli.js');
const npx = join(npmCli, 'npx-cli.js');

const isScript = (file) => {
  try {
    return readFileSync(file).subarray(0, 2).toString() === '#!';
  } catch {
    return false;
  }
};

/** Runs Node with `args` and returns its result and any forbidden programs. */
function watch(args, input = '') {
  const options = { cwd: work, input, encoding: 'utf8', timeout: 60_000 };
  if (process.platform === 'darwin') {
    const allowed = [node, ...SHELLS].map((file) => `(literal "${file}")`);
    const profile = `(version 1)(allow default)(deny process-exec*)(allow process-exec* ${allowed.join(' ')} (regex #"\\.js$"))`;
    const result = spawnSync(
      '/usr/bin/sandbox-exec',
      ['-p', profile, node, ...args],
      options,
    );
    const refused = /EPERM|Operation not permitted/.test(result.stderr);
    return { ...result, forbidden: refused ? [result.stderr] : [] };
  }
  const log = join(work, 'exec.log');
  const result = spawnSync(
    'strace',
    [
      '-f',
      '-qq',
      '-s4096',
      '-etrace=execve,execveat',
      '-o',
      log,
      node,
      ...args,
    ],
    options,
  );
  if (result.error) throw result.error;
  const started = [
    ...readFileSync(log, 'utf8').matchAll(
      /execve(?:at)?\((?:\w+, )?"([^"]+)".*= 0$/gm,
    ),
  ].map(([, file]) => file);
  // An empty log would mean strace didn't work, not that nothing ran.
  if (!started.includes(node)) throw new Error('strace recorded nothing');
  const system = [node, ...SHELLS.map((file) => realpathSync(file))];
  const forbidden = started.filter(
    (file) =>
      !system.includes(realpathSync(resolve(work, file))) &&
      !isScript(resolve(work, file)),
  );
  return { ...result, forbidden };
}

function check(name, args, { input, status = 0, shows } = {}) {
  const result = watch(args, input);
  const problems = [];
  if (result.forbidden.length > 0)
    problems.push(`started: ${result.forbidden.join(', ')}`);
  if (result.status !== status) problems.push(`exit code ${result.status}`);
  if (shows && !result.stdout.includes(shows))
    problems.push(`printed ${JSON.stringify(result.stdout)}`);
  if (problems.length > 0)
    throw new Error(`${name}: ${problems.join('; ')}\n${result.stderr}`);
  console.log(`ok  ${name}`);
}

try {
  const { version, name } = JSON.parse(
    readFileSync(join(root, 'packages/hello-rust/package.json'), 'utf8'),
  );
  const libc = process.platform === 'linux' ? '-gnu' : '';
  const base = name.replace('@', '').replace('/', '-');
  const files = [
    `${base}-${process.platform}-${process.arch}${libc}-${version}.tgz`,
    `${base}-${version}.tgz`,
  ].map((file) => join(tarballs, file));
  writeFileSync(join(work, 'package.json'), '{"private":true}');

  // First prove that the watching works.
  const binary = ['release', 'debug']
    .map((profile) => join(root, 'target', profile, 'hello-rust'))
    .find(existsSync);
  if (!binary) throw new Error('Build the Rust command line first.');
  copyFileSync(binary, join(work, 'separate-binary'));
  const control = watch([
    '-e',
    `const r = require('node:child_process').spawnSync('./separate-binary', ['greet']); if (r.error) throw r.error;`,
  ]);
  if (control.forbidden.length === 0)
    throw new Error('A separate executable went unnoticed.');
  console.log('ok  a separate executable is noticed');
  rmSync(join(work, 'separate-binary'));

  check('npm install', [
    npm,
    'install',
    '--offline',
    '--no-audit',
    '--no-fund',
    ...files,
  ]);

  // Nothing in the packages is a program, apart from the add-on Node loads.
  const installed = join(work, 'node_modules', dirname(name));
  const programs = readdirSync(installed, {
    recursive: true,
    withFileTypes: true,
  })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name))
    .filter((file) => {
      const magic = readFileSync(file).subarray(0, 4).toString('hex');
      return ['7f454c46', 'cffaedfe', 'cafebabe'].includes(magic);
    });
  if (programs.length !== 1 || !programs[0].endsWith('.node'))
    throw new Error(`Native files installed: ${programs.join(', ')}`);
  console.log(`ok  the only native file is ${basename(programs[0])}`);

  const cli = [npx, '--offline', 'hello-rust'];
  check('npx hello-rust greet', [...cli, 'greet', 'Ada'], {
    shows: 'Hello, Ada!',
  });
  check(
    'npx hello-rust greet-many',
    [...cli, 'greet-many', '--pause-ms', '1', '--format', 'json'],
    {
      input: 'Ada\nBo\n',
      shows: '{"greetings":[',
    },
  );
  check('npx hello-rust fails with the right code', [...cli, 'greet', ' '], {
    status: 1,
  });
  check('npx hello-rust mcp', [...cli, 'mcp'], {
    input: [
      '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"check","version":"0"}}}',
      '{"jsonrpc":"2.0","method":"notifications/initialized"}',
      '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"greet","arguments":{"name":"Ada"}}}',
      '',
    ].join('\n'),
    shows: 'Hello, Ada!',
  });
  check(
    'import from TypeScript',
    [
      '--input-type=module',
      '-e',
      `import { greet } from '${name}'; console.log(greet('Ada').message);`,
    ],
    { shows: 'Hello, Ada!' },
  );
} finally {
  rmSync(work, { recursive: true, force: true });
}
