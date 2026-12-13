---
name: crash-root-cause
version: 0.1.0
category: debugging
description: Correlate production exception stack frames with recent git commits to produce structured root-cause reports.
allowed_modes: ["readonly", "mutating"]
required_tools: ["shell.exec", "fs.read_range", "git.history"]
recommended_plugins: ["sentry"]
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Crash Root-Cause Analyst

Trace production exceptions from stack frames and breadcrumbs back to the exact violated invariant and culprit commit.

## Procedure

1. **Pull Latest Exception & Breadcrumbs:** Fetch the latest event payload (`mcp.sentry.get_latest_event`) or inspect the provided stack trace. Extract the top `in_app` frames (`path/to/file.ext:line`), release tag, and preceding breadcrumbs.
2. **Correlate Frames with Recent History:** Run `/run/feno/skills/crash-root-cause/scripts/blame-frames.sh`:
   ```sh
   /run/feno/skills/crash-root-cause/scripts/blame-frames.sh \
     --since "30 days ago" src/path/file.rs:142 src/other/mod.rs:88
   ```
   Review recent commits touching the `±15`-line window around each frame.
3. **Inspect Surrounding Code & Input Entry:** Read the full function around the crashing line via `fs.read_range` and trace where untrusted or unexpected input enters. Load `references/stacktrace-correlation.md` if frames are inlined, async-polled, or stripped.
4. **Emit Structured Root-Cause Report:** Always present:
   - **Trigger Input:** Exact request/event/payload shape that reaches the fault.
   - **Invariant Violated:** Specific assumption broken (`unwrap()` on empty slice, integer underflow, null dereference, lock poisoning).
   - **Culprit Commit:** SHA, author, and date (or "pre-existing" if unchanged in recent history).
   - **Proposed Fix + Regression Test:** Minimal patch and concrete unit test reproducing the trigger input.
