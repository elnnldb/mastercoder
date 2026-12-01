# 07 — Locks & deadlock detect

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

Locks form a wait-for graph; a cycle means deadlock — detect and abort a victim.

## Diagram

```text
  Wait-for graph: TxA -> TxB means A waits on lock held by B
  Deadlock iff cycle in wait-for digraph
```

## Labs

- `07-01` — Wait-for edge (`lab_07_01_wait_for_edge`)
- `07-02` — Cycle detect (`lab_07_02_cycle_detect`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
