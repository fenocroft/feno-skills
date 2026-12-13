---
name: release-notes-curator
version: 0.1.0
category: release
description: Digest git commit ranges since the latest tag and synthesize verified user-facing Markdown release notes.
allowed_modes: ["readonly", "mutating"]
required_tools: ["shell.exec", "git.history"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Release Notes Curator

Generate accurate, user-facing release notes grounded in actual commit diffs rather than guessing from terse commit titles.

## Procedure

1. **Generate Range Digest:** Run `/run/feno/skills/release-notes-curator/scripts/git-range-digest.sh [<from_tag> [<to_ref>]]`. If `<from_tag>` is omitted, the script auto-discovers the latest `v*` SemVer tag, groups commits into `BREAKING`, `feat`, `fix`, `perf`, `security`, `docs`, and `other`, filters merge and lockfile-only bot noise, and lists touched top-level directories and contributors.
2. **Verify Ambiguous or Breaking Changes:** For every `BREAKING` commit and any terse or ambiguous title, inspect the actual commit body and diff (`git show <sha>`). **NEVER** guess what a commit changed from its subject line alone.
3. **Synthesize User-Facing Release Notes:** Load `references/changelog-conventions.md` via `skills.read_reference` if needed, then emit crisp Markdown organized into:
   - **Highlights** (2–4 key outcomes)
   - **Breaking Changes & Upgrade Steps** (exact config/CLI migration commands)
   - **New Features**, **Bug Fixes**, **Security & Performance**
   - **Contributors**
