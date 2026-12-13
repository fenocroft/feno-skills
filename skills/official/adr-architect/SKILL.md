---
name: adr-architect
version: 0.1.0
category: release
description: Author concise MADR-style Architecture Decision Records grounded in verified code types, trade-offs, and invariants.
allowed_modes: ["mutating", "readonly"]
required_tools: ["fs.list_dir", "fs.read_range", "fs.write_atomic", "search.grep"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Architecture Decision Record (ADR) Architect

Write crisp, grounded Architecture Decision Records that capture hard constraints, rejected alternatives, and measurable verification criteria.

## Procedure

1. **Discover Existing ADRs:** Call `fs.list_dir` on `docs/adr/` (or `docs/decisions/`) to determine the next sequential number (`NNNN`) and match the repository's existing tone and structure.
2. **Load Template:** Read `references/adr-template.md` via `skills.read_reference`.
3. **Ground Every Claim in Code:** Use `search.grep` and `fs.read_range` to verify exact crate names, structs, protocol fields, and constraints before citing them. Never invent benchmark numbers or unverified API behaviors.
4. **Document At Least Two Rejected Alternatives:** For each alternative, explain concretely why it was rejected under the stated hard constraints.
5. **Write Atomic ADR File:** In `mutating` mode, write `docs/adr/NNNN-<slug>.md` via `fs.write_atomic` (or present the complete Markdown draft in `readonly` mode).
