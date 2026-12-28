# rust-template

A Hello World to copy when a project needs a Rust library that people can also use from TypeScript, a command line, and an AI assistant.

| You want                                                  | You use                                          | What runs              |
| --------------------------------------------------------- | ------------------------------------------------ | ---------------------- |
| A Rust library                                            | `hello-rust-core`                                | Rust                   |
| A command line, no JavaScript                             | `cargo install --path crates/cli`                | A standalone binary    |
| The same command line where separate binaries are blocked | `npx @mike-north/hello-rust`                     | Rust, loaded into Node |
| A TypeScript library                                      | `import { greet } from '@mike-north/hello-rust'` | Rust, loaded into Node |
| An MCP server over stdio                                  | `hello-rust mcp`, or the same through `npx`      | Either of the above    |

Nothing has been published yet, so the `npx` and `import` lines work only from the packed files (`pnpm check:package` makes and tests them).

## How it fits together

```
crates/core          the library: all behaviour, no input or output
crates/cli           run(args) -> exit code, plus a binary that only calls it
  src/output         prints any command as text, JSON or TOON
  src/mcp.rs         the MCP server
crates/node          the Node add-on: converts types, nothing else
packages/hello-rust  the npm package: a typed facade, and a bin that calls run(args)
```

The binary and the npm command line call the same `run` function. The add-on lives inside the Node process, so Rust uses the real stdin, stdout, terminal and signals. JavaScript forwards nothing.

## Rules this template keeps

- **Nothing started through Node runs a separate native executable.** `pnpm check:package` installs the packages and watches every program that starts, including during `npm install`. Clippy rejects `std::process::Command` in our own Rust code.
- **Commands know nothing about output formats.** They return one typed result, and may report progress on the way.
- **What people see can't drift from the JSON.** The human view is drawn from the result after a round trip through JSON, so it has nothing else to show.
- **Momentary progress is declared.** A type that implements `Momentary` is shown live to people and left out of JSON and TOON. Everything else is included.
- **`--format json` prints exactly one document on stdout,** either the result or `{"error":{"code","message"}}`. A mistyped option is the exception: it prints help on stderr and exits with 2.

## Add a command

1. Write the function in `crates/core`. Return a struct that derives `Serialize`, `Deserialize` and `PartialEq`.
2. In `crates/cli/src/lib.rs`, add the arguments to `Command` and call `report`, or `report_live` if it shows progress.
3. Write `impl Outcome for YourResult {}`. Text, JSON and TOON all work. `count-letters` is an example.
4. For a nicer human view, override `view` and build it from the components in `output/view.rs`.

To offer it over MCP or from TypeScript too, add it to `mcp.rs` or to `crates/node` and the facade.

## Work on it

You need Rust (the version in `rust-toolchain.toml` installs itself through rustup), Node 22 or newer, and pnpm. The package check also needs `strace` on Linux.

```sh
pnpm install
pnpm build
pnpm check           # formatting, clippy, types
pnpm test            # Rust tests, then the two command lines compared
pnpm check:package   # pack, install and watch
```

Pull requests check one platform. The **Packages** workflow builds and tests Linux x64, Linux ARM and Mac ARM, and keeps the npm packages and binaries as workflow artifacts. It doesn't publish.

## Start a project from this

Replace `hello-rust`, `hello_rust` and the `@mike-north` scope everywhere, rename `packages/hello-rust`, and choose a licence. Then replace the greeting code in `crates/core`.
