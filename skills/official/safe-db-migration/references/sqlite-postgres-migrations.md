# SQLite WAL & PostgreSQL Migration Safety Rules

## SQLite (WAL Mode)
- **`ALTER TABLE` Limits:** `ALTER TABLE ADD COLUMN` cannot add `NOT NULL` columns without a constant default, nor add `UNIQUE` or `PRIMARY KEY` constraints.
- **12-Step Table Rebuild:** Set `PRAGMA foreign_keys=OFF;` **before** `BEGIN TRANSACTION;` (it is a no-op inside a transaction!). Create `new_table`, copy rows, `DROP TABLE old_table`, `ALTER TABLE new_table RENAME TO old_table`, recreate all indexes/triggers, run `PRAGMA foreign_key_check;`, `COMMIT;`, then re-enable `PRAGMA foreign_keys=ON;`.
- **Covering FK Indexes:** SQLite does NOT auto-index foreign key columns. Always pair `REFERENCES parent(id) ON DELETE CASCADE` with `CREATE INDEX idx_child_parent_id ON child(parent_id);` to prevent full-table scans on parent deletes.
- **`sqlx` Literal Safety:** Keep DDL queries as static string literals; never interpolate untrusted identifiers.

## PostgreSQL (Online Migrations)
- **Non-Blocking Indexes:** Use `CREATE INDEX CONCURRENTLY` (outside a transaction block) so writes are not blocked.
- **Safe `NOT NULL` Addition:** Add `CHECK (col IS NOT NULL) NOT VALID`, run `ALTER TABLE ... VALIDATE CONSTRAINT ...` (takes `SHARE UPDATE EXCLUSIVE`, not `ACCESS EXCLUSIVE`), then `SET NOT NULL`.
- **Expand-and-Contract:** Add new column -> dual-write -> backfill in batches -> switch reads -> drop old column in a subsequent release.
