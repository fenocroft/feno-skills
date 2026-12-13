---
name: ci-failure-fixer
version: 0.1.0
category: debugging
description: Reproduce failing CI jobs locally with exact flags and environment parity before applying minimal verified fixes.
allowed_modes: ["mutating", "readonly"]
required_tools: ["shell.exec", "git.status", "fs.apply_patch"]
recommended_plugins: ["github", "forgejo", "gitlab"]
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# CI Failure Fixer

Diagnose and repair broken CI pipelines by reproducing the exact runner command and environment locally before editing code.

## Procedure

1. **Fetch Bounded Failure Logs:** Call `get_ci_logs(failed_only: true)` on the active forge MCP plugin (`github`, `forgejo`, or `gitlab`) to extract the failing step name, exit code, and error tail.
2. **Extract Exact Runner Command:** Read the workflow YAML (`.github/workflows/*.yml`, `.gitlab-ci.yml`, or `.forgejo/workflows/*.yml`) for the failing job. Note all compiler flags (`RUSTFLAGS`, `--locked`, `--all-targets`, `--no-default-features`), tool versions, and environment variables (`TZ=UTC`, `LC_ALL=C`).
3. **Consult Environment Parity Checklist:** Load `references/ci-env-parity.md` via `skills.read_reference` when the failure does not immediately reproduce locally.
4. **Reproduce Before Editing:** Run the exact extracted command inside `feno-croft` and confirm the same error reproduces. Do not guess-patch blind.
5. **Apply Minimal Fix:** Patch only the root cause with `fs.apply_patch`. Avoid unrelated refactors or weakening lints (`#[allow(...)]`) unless strictly justified.
6. **Re-Run Full Matrix:** Re-run formatting, lint (`clippy -D warnings`), lockfile checks (`--locked`), and the full test suite locally.
7. **Commit & Optionally Watch:** In `mutating` mode, commit cleanly on the feature branch (never force-push `main`) and optionally sleep-watch the new CI run via `events.watch_and_sleep`.
