# Standards & references — SQL / RDBMS

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-sql-mindset` | SQL standard high-level; OLTP/OLAP industry practice | Workload + ACID |
| `01-relational-algebra-sketch` | Relational algebra (Codd); SQL mapping | σ / π / join |
| `02-sql-select-where-order` | **SQL standard** SELECT (high-level) | AST + evaluate |
| `03-joins-nested-loop-hash-sketch` | Postgres query planner concepts (joins) | Nested-loop / hash |
| `04-indexes-btree-mental` | **Postgres docs** — indexes / B-tree concepts | Equality + range |
| `05-transactions-isolation` | **ANSI SQL isolation** levels | Anomalies catalog |
| `06-mvcc-visibility-sketch` | **Postgres MVCC** visibility concepts | xmin/xmax / snapshot |
| `07-locks-deadlock-detect` | Postgres locking / deadlock concepts | Wait-for graph |
| `08-wal-redo-sketch` | **Postgres WAL** / crash recovery concepts | Log-before-data |
| `09-checkpoint-recovery-sketch` | Postgres checkpoints / recovery | Redo from LSN |
| `10-online-ddl-expand-contract` | Expand/contract DDL (industry) | Nullable → constrain |
| `11-migrations-version-gate` | Schema migration versioning (industry) | Monotonic gate |
| `12-connection-pool-timeouts` | Connection pool practice (industry) | Acquire timeout |
| `13-prepared-statements-inject-safe` | **OWASP SQL Injection** — **defensive** | Parameterize only |
| `14-explain-cost-sketch` | Postgres EXPLAIN / cost model concepts | Seq vs index |
| `15-delivery-backup-pitr-sketch` | Postgres backup / continuous archiving / PITR | Base + WAL |

Primary anchors:

- **[SQL standard (high-level)](https://en.wikipedia.org/wiki/SQL)** — SELECT / transaction vocabulary (labs are sketches, not a full standard implementation)
- **[PostgreSQL documentation](https://www.postgresql.org/docs/current/)** — MVCC, WAL, indexes, EXPLAIN, backup/PITR concepts
- **[ANSI / SQL isolation levels](https://en.wikipedia.org/wiki/Isolation_(database_systems))** — dirty / non-repeatable / phantom vocabulary
- **[OWASP SQL Injection](https://owasp.org/www-community/attacks/SQL_Injection)** — high-level **defensive** guidance (parameterized queries); never attack recipes in this track

Live Postgres / managed RDBMS follow-ons are out of lab scope.
