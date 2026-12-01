# 00 — SQL mindset

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

OLTP = many short transactional R/W; OLAP = analytical scans/aggs. ACID is the contract for correctness under concurrency and failure.

## Diagram

```text
  App write path                 Analytics path
  +----------+                  +----------+
  |  OLTP    |  many small      |  OLAP    |  few large
  |  txns    |  random R/W      |  scans   |  sequential
  +----+-----+                  +----+-----+
       |                             |
  ACID: A C I D                 column-ish / agg focus
```

## Labs

- `00-01` — OLTP vs OLAP (`lab_00_01_oltp_vs_olap`)
- `00-02` — ACID properties (`lab_00_02_acid_properties`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
