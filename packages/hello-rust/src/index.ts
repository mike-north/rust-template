import { type Greeting, native } from './native.js';

export type { Greeting };

/**
 * Greets `name`, ignoring whitespace around it.
 *
 * @throws If `name` is blank. The error's `code` is `InvalidArg`.
 */
export function greet(name: string): Greeting {
  return native.greet(name);
}
