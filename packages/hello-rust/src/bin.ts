#!/usr/bin/env node
import { native } from './native.js';

// Rust uses this process's own stdin, stdout and stderr. Don't touch
// process.stdin or process.stdout here: Node would change how they behave.
process.exit(native.runCli(process.argv.slice(2)));
