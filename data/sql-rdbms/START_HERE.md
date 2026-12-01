# Start here

Goal: **hardcore mastery** of **SQL / RDBMS mental models** — OLTP vs OLAP,
relational algebra, SELECT evaluation, physical joins, B-tree indexes,
isolation/anomalies, MVCC visibility, locks/deadlocks, WAL redo, checkpoint
recovery, online DDL expand/contract, migration version gates, connection
pools, **defensive** prepared statements, EXPLAIN cost sketches, and
backup/PITR — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without a live Postgres**. Industry vocabulary
comes from Postgres docs and ANSI SQL/isolation — labs use in-memory sketches.

**Safety:** SQL injection *defense* only (parameterize vs reject concat) —
never exploit kits or attack recipes.

## Session 1

```bash
cd mastercoder/data/sql-rdbms
make lab 00-01
# or: cargo test -p m00_sql_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-sql-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → algebra → SELECT → joins → indexes
05–09   isolation → MVCC → locks → WAL → checkpoint/recovery
10–14   online DDL → migrations → pools → prepared stmts → EXPLAIN
15      backup / PITR delivery
projects/  proof
```

## Next action

Open `00-sql-mindset/src/lab_00_01_oltp_vs_olap.rs`, run `make lab 00-01`, blank and rebuild.
