import { createRequire } from 'node:module';

/** One person, greeted. */
export interface Greeting {
  /** Who was greeted. */
  name: string;
  /** What was said to them. */
  message: string;
}

/** What the Rust add-on exports. Keep in step with `crates/node/src/lib.rs`. */
interface Native {
  greet(name: string): Greeting;
  runCli(args: string[]): number;
}

const target = `${process.platform}-${process.arch}${process.platform === 'linux' ? '-gnu' : ''}`;

// napi-rs can generate a loader, but on Linux it may run `ldd` to identify the C
// library. This package must never start an executable, so it has its own.
function load(): Native {
  const require = createRequire(import.meta.url);
  const candidates = [
    `../native/hello-rust.${target}.node`, // a local build
    `@mike-north/hello-rust-${target}`, // the installed platform package
  ];
  const errors: unknown[] = [];
  for (const candidate of candidates) {
    try {
      return require(candidate) as Native;
    } catch (error) {
      errors.push(error);
    }
  }
  throw new AggregateError(
    errors,
    `hello-rust has no working native add-on for ${target}. If this platform is supported, reinstall without --omit=optional.`,
  );
}

export const native: Native = load();
