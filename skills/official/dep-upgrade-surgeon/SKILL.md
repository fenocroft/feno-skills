---
name: dep-upgrade-surgeon
version: 0.1.0
category: refactoring
description: Summarize lockfile version jumps cleanly, repair breaking upstream APIs, and audit duplicate transitive crates.
allowed_modes: ["mutating"]
required_tools: ["shell.exec", "fs.read_range", "fs.apply_patch"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Dependency Upgrade Surgeon

Upgrade dependencies cleanly without flooding context with raw lockfile diffs or downgrading the target package.

## Procedure

1. **Summarize Lockfile Changes:** Run `/run/feno/skills/dep-upgrade-surgeon/scripts/lockfile-diff.sh` to condense `Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `go.sum`, or `uv.lock` changes into a compact `< 60`-line summary of major/minor jumps, additions, and duplicate multi-version crates.
2. **Collect All Compiler Errors in One Pass:** Run the full workspace check (`cargo check --all-targets`, `go test -c ./...`, or `tsc --noEmit`) to see every breaking call site together.
3. **Adapt Call Sites to Upstream APIs:** Update call sites to the new traits, method signatures, or feature flags rather than pinning deprecated compatibility shims or reverting the upgrade. Consult `references/semver-breakage-playbook.md` via `skills.read_reference` for ecosystem-specific tactics.
4. **Audit Duplicate Transitive Versions:** Check `cargo tree -d` / lockfile summary for accidental duplicate major versions (`tokio`, `http`, `serde`, `openssl`) introduced by feature unification or mismatched sibling crates.
5. **Run Full Verification Suite:** Verify formatting, lints, `--locked` build, and the complete test suite pass cleanly.
