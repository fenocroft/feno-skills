# CI vs. Local Environment Parity Checklist

When CI fails while a local run passes, check these six divergence classes in order:

1. **Lockfile & Dependency Drift:** CI runs with `--locked` / `--frozen-lockfile` / `npm ci`. Verify `Cargo.lock` or lockfiles are committed and match manifest versions.
2. **Strict Warning Flags:** CI commonly sets `RUSTFLAGS="-D warnings"`, `cargo clippy --all-targets -- -D warnings`, `go vet`, or `eslint --max-warnings=0`.
3. **Feature-Flag & Target Matrices:** Test `--no-default-features`, `--all-features`, `--all-targets`, and doc-tests (`cargo test --doc`), which default `cargo test` may skip.
4. **Case-Sensitive Linux Paths:** macOS APFS is case-insensitive by default; Linux CI runners fail on mismatched import/file casing (`Foo.rs` vs `foo.rs`).
5. **Locale, Timezone & Empty Env:** CI runners typically run with `TZ=UTC`, `LC_ALL=C`, no `$USER` git config, and no developer `.env` files. Reproduce with `env -i PATH="$PATH" HOME="$TMPDIR" TZ=UTC LC_ALL=C ...`.
6. **Compiler / MSRV Skew:** Compare `rustc --version`, `node -v`, `go version`, or `python3 --version` against the workflow matrix and `rust-version` in `Cargo.toml`.
