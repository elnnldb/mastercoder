# 04 — Indexes / B-tree mental model

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

B-tree indexes turn equality into a path to a leaf and ranges into ordered leaf walks.

## Diagram

```text
  B-tree (mental): root -> internal keys -> leaf (key, rowid)
  Equality: follow keys to leaf; Range: walk sibling leaves
```

## Labs

- `04-01` — Equality lookup (`lab_04_01_equality_lookup`)
- `04-02` — Range scan (`lab_04_02_range_scan`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
