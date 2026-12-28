import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { text } from 'node:stream/consumers';
import { fileURLToPath } from 'node:url';

const path = (relative: string): string =>
  fileURLToPath(new URL(relative, import.meta.url));

/** How to start each version of the command line. */
export const versions = {
  Rust: [path('../../../target/debug/hello-rust')],
  Node: [process.execPath, path('../dist/bin.js')],
} as const;

export type Version = keyof typeof versions;

export interface Result {
  code: number | null;
  signal: NodeJS.Signals | null;
  stdout: string;
  stderr: string;
}

export function start(command: readonly string[]) {
  const [file = '', ...args] = command;
  return spawn(file, args, { stdio: 'pipe' });
}

export async function run(
  command: readonly string[],
  stdin = '',
): Promise<Result> {
  const child = start(command);
  child.stdin.on('error', () => {}); // the command may exit without reading it
  child.stdin.end(stdin);
  const [stdout, stderr, [code, signal]] = await Promise.all([
    text(child.stdout),
    text(child.stderr),
    once(child, 'close') as Promise<[number | null, NodeJS.Signals | null]>,
  ]);
  return { code, signal, stdout, stderr };
}
