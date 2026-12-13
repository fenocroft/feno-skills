# Author a host-side stdio plugin

Use [feno-plugin-sdk v0.1.0](https://github.com/fenocroft/feno-plugin-sdk/tree/v0.1.0)
and its [API guide](https://github.com/fenocroft/feno-plugin-sdk/blob/v0.1.0/API.md).
FenoCroft v0.2.0 hosts MCP plugins outside the croft. Review the exact binary,
its OS identity and permissions, any approved upstream endpoints, and the
agent attachment separately. An MCP schema describes a tool; it is not a
permission check.

For ordinary tools use `ToolPlugin` and `serve_tools`. For SEP-3415 events,
implement `events::Sep3415EventSource` and use `serve_events` (or
`serve_tools_events` for the combined case). Start without historical replay
on a cursorless subscription, then check stable event IDs and cursor scope,
resume, and rejection using fixtures. For ChatOps use
`chat::FenoChatPlugin` and `serve_chat` for the reserved chat tools and
inbound notifications. See `feno-mcp-systemd` for a tools/events adapter with
scoped operations and `feno-mcp-ntfy` for a chat adapter. Use only the capabilities
the request needs.

## Working example

Read `fixture-plugin/Cargo.toml` and `fixture-plugin/src/main.rs` and save them
under those paths. The sample implements one read-only tool, `get_item`, for
one hard-coded identifier, `intro`. It never launches a process, reads a
credential, or accesses the network at runtime.

With Rust 1.94 or later, in the sample project:

```sh
cargo generate-lockfile
cargo test --locked
cargo build --locked
./target/debug/feno-mcp-fixture --tools-json |
  jq -e 'length == 1 and .[0].name == "get_item" and .[0].annotations.readOnlyHint'
```

Generating the lockfile can fetch public dependencies. Keep the lockfile for
future builds. The bundled SDK harness test covers `initialize`, `tools/list`,
the valid call and two rejected inputs. `--tools-json` emits a raw schema
array and exits without opening a session; on the MCP wire, `tools/list`
returns an object with a `tools` array.

## Least-privilege configuration for operator review

[`fixture-plugin/fenod-example.toml`](fixture-plugin/fenod-example.toml)
illustrates the three config pieces. The operator can merge them into a
disposable profile after reviewing the source and choosing an absolute path
to the tested binary. Add the attachment and the policy entry to the intended
existing agent; do not replace its other policy rules. Expose one tool, mark
only that tool read-only, and leave `trust_readonly_annotations = false` so
server metadata cannot broaden readonly exposure. In the model the tool name
is `mcp.fixture.get_item`. A successful schema test is not evidence of a
running host attachment.

Stdio starts with a cleared environment. The fixture passes no variables.
If an operator later integrates an authenticated service, show only names:
for example `[mcp_plugins.tracker.env_from_host]` with
`TRACKER_TOKEN = "FENO_TRACKER_TOKEN"` for stdio, or
`bearer_token_env = "FENO_TRACKER_TOKEN"` for HTTP. Leave values and host
configuration to the operator. Do not put credential values in drafts,
fixtures, command arguments, child stdout, errors, or source files. For a
future write tool, keep it out of `readonly_tools`, give it its own exact
approval rule, and enforce resource scope in the plugin.
