---
name: safe-db-migration
version: 0.1.0
category: refactoring
description: Design and verify backwards-compatible SQLite WAL and PostgreSQL schema migrations with covering foreign-key indexes.
allowed_modes: ["readonly", "mutating"]
required_tools: ["fs.read_range", "search.grep", "shell.exec"]
recommended_plugins: []
author: "Fenocroft Maintainers"
license: "Apache-2.0 OR MIT"
---

# Safe Database Migration Engineer

Author, review, and test SQLite and PostgreSQL schema migrations without table-lock outages, broken foreign keys, or unindexed cascades.

## Procedure

1. **Inspect Existing Sequential Migrations:** Read existing migration files (`migrations/*.sql` or embedded `MIGRATIONS` slices) to match numbering, transaction semantics, and naming conventions.
2. **Audit All Read & Write Queries:** Use `search.grep` to locate every SQL query referencing affected tables or columns. Ensure columns removed or renamed follow expand-and-contract when rolling deploys apply.
3. **Enforce Foreign-Key Index & Engine Rules:** Load `references/sqlite-postgres-migrations.md` via `skills.read_reference` and verify:
   - Every `REFERENCES ... ON DELETE CASCADE` column has a covering `CREATE INDEX`.
   - SQLite table rebuilds follow the 12-step procedure (`PRAGMA foreign_keys=OFF` outside transaction, `PRAGMA foreign_key_check` before commit).
   - PostgreSQL indexes use `CREATE INDEX CONCURRENTLY` outside transaction blocks and avoid `ACCESS EXCLUSIVE` full-table rewrites.
4. **Verify Both Fresh & Upgrade Paths:** Write or run a test that (a) initializes a brand-new database from migration 1..N, and (b) seeds realistic rows at schema N-1, applies migration N, and verifies row integrity and `PRAGMA foreign_key_check`.
