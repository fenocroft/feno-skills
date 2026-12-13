# Benchmark Statistical Rigor Notes

- **Why Median + MAD over Mean + StdDev:** Wall-clock latency distributions on shared Linux hosts are right-skewed by GC pauses, kernel preemption, and page faults. A single outlier spikes mean/stddev, whereas median and MAD (median absolute deviation) stay robust.
- **Significance Gate (`delta > 2 * MAD`):** Treat any delta smaller than `2 * max(MAD_a, MAD_b)` as indistinguishable from host noise.
- **Warmup Runs:** Always run `--warmup >= 2` to populate page cache, dynamic linker caches, and JIT/SQLite statement caches before recording timed samples.
- **Microbenchmark Caveat:** Ensure benchmarked binaries are built with `--release` and that dead-code elimination (`std::hint::black_box`) does not optimize away the measured work.
