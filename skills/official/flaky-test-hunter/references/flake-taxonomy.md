# Flaky Test Root-Cause Taxonomy

| Class | Classic Symptom | Deterministic Fix |
| --- | --- | --- |
| **Wall-Clock Sleep Race** | Passes locally, fails under CPU contention (`--parallel-load 2`). | Replace `sleep(50ms)` with channels, `Notify`, condition variables, or polling with a state predicate. |
| **Port / Socket Collision** | `Address already in use` when tests run in parallel. | Bind `127.0.0.1:0` and read `local_addr()`, or create Unix sockets inside per-test `TempDir`. |
| **Unordered Iteration** | Output order flips between runs (`HashMap`, `HashSet`, `readdir`). | Sort keys/entries before asserting or switch to `BTreeMap` / `BTreeSet`. |
| **Shared Temp / SQLite Path** | `database is locked` or missing file during concurrent test teardown. | Use unique `tempfile::tempdir()` per test; avoid hardcoded `/tmp/test.db`. |
| **Timezone / Midnight Drift** | Fails only near UTC midnight or DST transitions. | Inject a deterministic clock/timestamp instead of calling `Utc::now()` or `Local::now()`. |
| **Async Task Drop Race** | Shutdown/cancel check races with spawned worker cleanup. | Await `JoinHandle` explicitly and register `notified().enable()` before mutating shared state. |
