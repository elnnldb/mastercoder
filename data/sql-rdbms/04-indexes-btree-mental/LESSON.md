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

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
