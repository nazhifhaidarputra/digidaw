# karbeat-mcp

An MCP server for creating and editing `.dgdaw` project files. It is a development tool: no other crate depends on it, and the app is built without it.

It edits through `karbeat-core-api` with a real audio engine but no sound card. An edit that the app would reject is rejected here too, each tool call is one undo step, and the app's own code writes the file.

## Running it

`.mcp.json` in the repository root starts it for Claude Code. Build it once beforehand, because a client may give up waiting for the first build:

```sh
cargo build --manifest-path rust/Cargo.toml -p karbeat-mcp -j 4
```

Other clients can run the same `cargo run` command and talk to it over standard input and output. The log goes to standard error; set `RUST_LOG` to see more than warnings.

## Conventions

- One project is open at a time. Nothing is on disk until `project_save`, which reads the file back and compares it.
- `project_save` needs `overwrite` to replace a file. `project_new` and `project_open` need `discard_changes` when there are unsaved changes.
- Positions and lengths are in beats of a quarter note, counted from 0.
- Tracks, buses, patterns, and audio sources go by name. When two share a name, use `id:` and the number from the error message.
- A plugin is the name of its track, or `channel/effect`, where the effect is its name or its place in the chain: `Lead`, `Lead/Delay`, `bus:Drums/2`, `master/1`.
- Parameters go by path (`filter0/cutoff`) or by name, in their own units. Choices go by name. `parameters_get` with `details` shows limits and choices.
- `render` writes a 32-bit WAV file. With `sections` it also measures each part between two cue markers.
- Projects with external plugins are refused. Edit those in the app.

## Adding a tool

Write the request struct and the function in `src/tools/`, then add a method to `src/server.rs`. Doc comments on the request become the descriptions that the client sees, so write them for someone who has not read the code. Changes to the project go through `DawContext::edit` or a function of `karbeat-core-api`.
