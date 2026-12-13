---
name: flaky-test-hunter
version: 0.1.0
category: debugging
description: Stress-run nondeterministic tests under scheduler load to capture first failure logs and replace timing races.
allowed_modes: ["readonly", "mutating"]
required_tools: ["shell.exec", "search.grep"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Flaky Test Hunter

Reproduce nondeterministic test failures reliably, classify their concurrency or environment root cause, and replace timing assumptions with deterministic synchronization.

## Procedure

1. **Baseline Stress Run (25x):** Execute the suspect test via `/run/feno/skills/flaky-test-hunter/scripts/repeat-stress.sh`:
   ```sh
   /run/feno/skills/flaky-test-hunter/scripts/repeat-stress.sh \
     --runs 25 --parallel-load 2 -- <test_command...>
   ```
   The script writes only the first passing baseline log, the first failing log, and min/median/max duration ms into `${TMPDIR:-/tmp}/flake-report-<pid>/` so context stays clean.
2. **Classify Root Cause:** Read `references/flake-taxonomy.md` via `skills.read_reference` and compare the passing vs. failing log to classify the failure:
   - Wall-clock `sleep` race / scheduler starvation
   - Port collision or uncleaned socket/tmp path
   - Unordered hash-map/set iteration
   - Async task drop or channel close race
   - Timezone / DST / midnight boundary drift
3. **Fix Deterministically:**
   - Replace `sleep()` synchronization with explicit channels, `Notify`, barriers, readiness polls with generous upper bounds, or mock clocks.
   - **NEVER** "fix" a flake merely by increasing a sleep duration.
   - Bind ephemeral ports (`127.0.0.1:0`) and isolate temporary directories per test (`tempfile::tempdir()`).
4. **Verify 50x Green Pass:** Re-run `repeat-stress.sh --runs 50 --parallel-load 2 -- <test_command...>` and assert 50/50 passes with zero orphaned background processes.
