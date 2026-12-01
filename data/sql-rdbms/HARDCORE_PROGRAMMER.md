# Hardcore programmer alignment — SQL / RDBMS

Not “run queries in a GUI.” **Own the engine mental models** — algebra under
SQL, physical joins, index paths, isolation anomalies, MVCC visibility,
wait-for deadlocks, WAL-before-data, checkpoint redo, expand/contract DDL,
migration gates, pool timeouts, parameterized queries, EXPLAIN cost, PITR.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| OLTP vs OLAP + ACID checklist | Live Postgres admin |
| σ / π / join on toy relations | Full optimizer / cost model |
| SELECT AST + filter/order | Full SQL parser (sqlparser crates OK later) |
| Nested-loop + hash join sketch | Parallel hash / merge join production |
| B-tree equality + range mental | Real page splits / GiST / BRIN |
| RC vs RR + anomaly catalog | Serializable SSI implementation |
| xmin/xmax snapshot visibility | Full heap/TOAST page layout |
| Wait-for edges + cycle detect | Deadlock detector tuning in production |
| WAL before data + redo apply | Full XLOG record formats |
| Checkpoint LSN + recover | Continuous archiving ops runbooks |
| Expand/contract DDL steps | Concurrent index builds on live clusters |
| Version table + gate apply | Flyway/Liquibase product lock-in |
| Pool acquire + timeout | PgBouncer / cloud pooler ops |
| Parameterize + **concat reject** | SQLi **attack** recipes (**forbidden**) |
| Seq vs index cost sketch | Real EXPLAIN ANALYZE against Postgres |
| Base backup + WAL ship mental | Barman/pgBackRest production pipelines |

## How the pieces fit

```
00 Mindset ──► 01 Algebra ──► 02 SELECT ──► 03 Joins ──► 04 Indexes
        │
        └──── 05 Isolation ──► 06 MVCC ──► 07 Locks ──► 08 WAL ──► 09 Checkpoint
                              │
         10 Online DDL ──► 11 Migrations ──► 12 Pools ──► 13 Prepared (defense)
                              │
         14 EXPLAIN cost ──► 15 Backup / PITR
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Mindset / ACID | 00 | Workload class + durability contract |
| Query model | 01–04 | Algebra → AST → join → index path |
| Concurrency | 05–07 | Anomalies, visibility, deadlocks |
| Durability | 08–09, 15 | WAL, checkpoint, PITR |
| Evolve schema | 10–11 | Expand/contract + version gate |
| Runtime hygiene | 12–14 | Pools, params, cost sketch |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
