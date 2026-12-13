---
name: fenocroft-plugin-author
version: 0.1.0
category: refactoring
description: Build and test MCP plugins.
allowed_modes: ["readonly", "mutating"]
required_tools: ["skills.read_reference"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# FenoCroft Plugin Author

Help the operator write a host-side MCP plugin with the smallest useful interface.

1. **Pick the contract.** Prefer a single read-only tool over a general command or API proxy. Confirm the target FenoCroft and SDK versions, inputs, outputs, and trust boundary. For events or ChatOps, use the SDK's published contracts and check an existing adapter before adding capabilities.
2. **Start with fixtures.** Load `plugin-guide.md` and the `fixture-plugin/` source files via `skills.read_reference`. Keep schema discovery (`--tools-json`) usable offline before reading credentials. Validate inputs in the handler and bound results. Reserve stdout for the MCP protocol; log on stderr without payloads or secrets.
3. **Verify before proposing config.** In an authorized workspace, build and exercise the stdio handshake, tool discovery, a valid request, and rejected input using synthetic data. In read-only mode or without build tools, return complete files and test commands. Say which checks did not run.
4. **Hand off deployment.** Provide a separate FenoCroft config excerpt with an exact `expose_tools` and `readonly_tools` allowlist and matching agent policy. The operator reviews the code, artifacts, and permissions before enabling the plugin. Never install or attach it on the host, edit live `fenod` config, restart a service, request or retrieve credentials, or use live endpoints to validate a draft.
