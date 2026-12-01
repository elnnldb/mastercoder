# SQL / RDBMS — hardcore **engine mental models** (Rust)

Become expert at **relational database internals vocabulary** in Rust: OLTP vs
OLAP + ACID, relational algebra sketches, SELECT AST / filter / order, nested-loop
and hash joins, B-tree equality and range scans, isolation levels and anomaly
catalogs, MVCC xmin/xmax visibility, wait-for deadlock detection, WAL redo,
checkpoint recovery, online DDL expand/contract, migration version gates,
connection pool timeouts, **defensive** prepared statements (parameterize vs
reject concat), EXPLAIN cost sketches, and base-backup / WAL-shipping PITR —
all **host-testable** (`cargo test --workspace --lib`).

> Live Postgres is an industry follow-on — **labs never require a running
> database server**.

## Safety

**DEFENSE ONLY** for injection topics. Teach parameterization and reject
string-concat SQL. This track never includes SQLi attack recipes or exploit kits.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/data/sql-rdbms
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [SQL mindset](./00-sql-mindset/) | OLTP/OLAP + ACID |
| 01 | [Relational algebra](./01-relational-algebra-sketch/) | Select/project/join |
| 02 | [SELECT / WHERE / ORDER](./02-sql-select-where-order/) | Toy AST + filter |
| 03 | [Physical joins](./03-joins-nested-loop-hash-sketch/) | Nested-loop + hash |
| 04 | [Indexes / B-tree](./04-indexes-btree-mental/) | Equality + range |
| 05 | [Transactions / isolation](./05-transactions-isolation/) | RC vs RR + anomalies |
| 06 | [MVCC visibility](./06-mvcc-visibility-sketch/) | xmin/xmax + snapshot |
| 07 | [Locks / deadlock](./07-locks-deadlock-detect/) | Wait-for + cycle |
| 08 | [WAL redo](./08-wal-redo-sketch/) | Log-before-data + redo |
| 09 | [Checkpoint recovery](./09-checkpoint-recovery-sketch/) | LSN + recover |
| 10 | [Online DDL](./10-online-ddl-expand-contract/) | Expand/contract |
| 11 | [Migrations](./11-migrations-version-gate/) | Version table + gate |
| 12 | [Connection pools](./12-connection-pool-timeouts/) | Acquire + timeout |
| 13 | [Prepared statements](./13-prepared-statements-inject-safe/) | Parameterize (defense) |
| 14 | [EXPLAIN cost](./14-explain-cost-sketch/) | Seq vs index sketch |
| 15 | [Backup / PITR](./15-delivery-backup-pitr-sketch/) | Base + WAL ship |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — no live Postgres, no network DB.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Safety: parameterization / reject-concat only — no SQLi attack content.
- Postgres/ANSI docs are vocabulary — not product lock-in.
