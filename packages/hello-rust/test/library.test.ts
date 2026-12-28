import { readFileSync } from 'node:fs';

import { expect, it } from 'vitest';

import { greet } from '../src/index.js';
import { run, versions } from './commands.js';

it('returns a typed result from Rust', () => {
  expect(greet(' Ada ')).toEqual({ name: 'Ada', message: 'Hello, Ada!' });
});

it('throws an error with a code', () => {
  expect(() => greet(' ')).toThrowError(
    expect.objectContaining({
      code: 'InvalidArg',
      message: 'name must not be blank',
    }),
  );
});

it('has the same version in npm and Rust', async () => {
  const { version } = JSON.parse(
    readFileSync(new URL('../package.json', import.meta.url), 'utf8'),
  ) as { version: string };
  expect((await run([...versions.Node, '--version'])).stdout).toBe(
    `hello-rust ${version}\n`,
  );
});
