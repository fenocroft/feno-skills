---
name: perf-regression-bench
version: 0.1.0
category: review
description: Measure before-and-after command latency with warmup, median, p95, and MAD to reject noisy optimizations.
allowed_modes: ["readonly", "mutating"]
required_tools: ["shell.exec", "git.status"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Performance Regression Benchmarker

Quantify latency changes with statistical discipline so regressions are caught early and noisy micro-optimizations are rejected.

## Procedure

1. **Measure Baseline First:** Before editing code, capture a clean baseline with `/run/feno/skills/perf-regression-bench/scripts/ab-bench.sh`:
   ```sh
   /run/feno/skills/perf-regression-bench/scripts/ab-bench.sh \
     --warmup 3 --runs 15 --cmd "<bench_command>"
   ```
   The harness auto-delegates to `hyperfine` if installed, or falls back to portable POSIX nanosecond/millisecond timing computing **min, median, p95, and MAD (median absolute deviation)**.
2. **Isolate Noise:** Avoid concurrent builds or heavy background disk I/O during measurement. When comparing two binaries or commands directly, pass `--cmd-a "<baseline>" --cmd-b "<candidate>"` so iterations interleave.
3. **Profile Before Optimizing:** Identify the actual hot loop, allocation, or syscall before modifying code. Consult `references/bench-statistics.md` via `skills.read_reference` for interpreting MAD and p95 shifts.
4. **Re-Measure & Apply Significance Gate:** After implementing the change, re-run `ab-bench.sh` with identical flags. Reject any optimization whose median improvement is `< 2 * MAD` (within noise) or that sacrifices readability without measurable gain.
