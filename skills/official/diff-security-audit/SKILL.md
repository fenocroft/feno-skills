---
name: diff-security-audit
version: 0.1.0
category: review
description: Scan git diffs for high-risk security sinks and trace concrete attacker-controlled data paths across trust boundaries.
allowed_modes: ["readonly"]
required_tools: ["fs.read_range", "search.grep", "git.diff"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Diff Security Auditor

Perform high-signal, read-only security review of pull requests and commit diffs without spamming theoretical or stylistic nitpicks.

## Procedure

1. **Scan Added Sink Surface:** Run `/run/feno/skills/diff-security-audit/scripts/diff-surface-scan.sh [<base_ref>]` to locate newly added `unsafe`, raw SQL formatting, process execution (`Command::new`/`sh -c`), path canonicalization/joins, unvalidated HTTP URLs, untagged deserializers, permissive `chmod`, or secret literals with exact `file:line` pointers.
2. **Trace Trust Boundaries:** For every flagged sink (and any changed auth, sandbox, parser, or IPC boundary), read callers via `fs.read_range` and `search.grep`. Load `references/systems-sec-checklist.md` via `skills.read_reference` to check TOCTOU, SSRF/DNS-rebinding, prompt-injection escapes, SQLite locks, and monotonic privilege narrowing.
3. **Eliminate False Positives:** **NEVER** report theoretical findings that lack a concrete attacker-controlled input path. If an input is strictly compile-time constant or validated upstream, omit it.
4. **Emit Severity-Ranked Findings:** Group verified issues by `CRITICAL`, `HIGH`, and `MEDIUM`, each containing:
   - Exact `file:line` location
   - Concrete exploit path (entry point -> sink)
   - Minimal drop-in patch recommendation
