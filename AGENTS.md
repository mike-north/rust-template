# For agents

Read `README.md` first. It has the layout, the rules and how to add a command.

- Put behaviour in `crates/core`. Keep the command line, MCP server and add-on thin.
- Never print from a command. Return a result and let `crates/cli/src/output` print it.
- Never read `process.stdin` or write to `process.stdout` in the npm command line. Node would change how the streams behave for Rust.
- Don't use napi-rs's generated JavaScript loader. On Linux it can run `ldd`, which breaks the rule against starting executables. `packages/hello-rust/src/native.ts` replaces it.
- Before handing off, run `pnpm build && pnpm check && pnpm test && pnpm check:package`.
