# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — sql mindset
- [ ] 00-01 OLTP vs OLAP
- [ ] 00-02 ACID properties

## 01 — relational algebra sketch
- [ ] 01-01 Select & project
- [ ] 01-02 Join op

## 02 — sql select / where / order
- [ ] 02-01 Toy AST
- [ ] 02-02 Filter rows

## 03 — joins: nested-loop & hash
- [ ] 03-01 Nested-loop join
- [ ] 03-02 Hash join sketch

## 04 — indexes / b-tree mental model
- [ ] 04-01 Equality lookup
- [ ] 04-02 Range scan

## 05 — transactions & isolation
- [ ] 05-01 RC vs RR
- [ ] 05-02 Anomaly catalog

## 06 — mvcc visibility sketch
- [ ] 06-01 xmin/xmax
- [ ] 06-02 Snapshot visible

## 07 — locks & deadlock detect
- [ ] 07-01 Wait-for edge
- [ ] 07-02 Cycle detect

## 08 — wal redo sketch
- [ ] 08-01 Log before data
- [ ] 08-02 Redo apply

## 09 — checkpoint & recovery
- [ ] 09-01 Checkpoint LSN
- [ ] 09-02 Recover from checkpoint

## 10 — online ddl expand/contract
- [ ] 10-01 Add nullable
- [ ] 10-02 Backfill & constrain

## 11 — migrations version gate
- [ ] 11-01 Version table
- [ ] 11-02 Gate apply

## 12 — connection pool timeouts
- [ ] 12-01 Pool acquire
- [ ] 12-02 Acquire timeout

## 13 — prepared statements (inject-safe)
- [ ] 13-01 Parameterize
- [ ] 13-02 Concat reject

## 14 — explain cost sketch
- [ ] 14-01 Seq scan cost
- [ ] 14-02 Index vs seq

## 15 — delivery: backup & pitr
- [ ] 15-01 Base backup
- [ ] 15-02 WAL ship mental

## Capstones
- [ ] join-executor
- [ ] isolation-anomaly-lab
- [ ] wal-redo-sim
- [ ] migration-expand-contract
- [ ] pool-timeout-lab
- [ ] sql-inject-gate
