# SemVer Breakage Migration Playbook

## Rust (`Cargo.toml` / `Cargo.lock`)
- Inspect duplicates with `cargo tree -d` and trace who pulls an older major version via `cargo tree -i <crate>@<ver>`.
- Check workspace feature unification: disabling `default-features = false` in one crate does not prevent another workspace member from enabling it.
- Verify `rust-version` (MSRV) when upgrading `serde`, `tokio`, `axum`, `sqlx`, or `reqwest`.

## Go (`go.mod` / `go.sum`)
- Major versions `>= v2` require updating import paths (`module/v2/...`) across all `.go` files.
- Always run `go mod tidy` after updating `go.mod` so `go.sum` stays pruned and consistent.

## TypeScript & Python (`package-lock.json`, `pnpm-lock.yaml`, `uv.lock`)
- Check peer dependency ranges before bumping framework majors (`react`, `eslint`, `pydantic`).
- Never hand-edit lockfiles; regenerate with the repository's pinned package manager and verify `--frozen-lockfile` / `npm ci`.
