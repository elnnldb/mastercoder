# 02 — SQL SELECT / WHERE / ORDER

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

## Mental model

SQL SELECT is an AST: projection list, FROM, optional WHERE, optional ORDER BY — evaluate filter then order.

## Diagram

```text
  SELECT cols FROM t WHERE pred ORDER BY k
         |           |        |
        Project     Scan    Filter+Sort
  AST: Select { proj, from, where?, order? }
```

## Labs

- `02-01` — Toy AST (`lab_02_01_toy_ast`)
- `02-02` — Filter rows (`lab_02_02_filter_rows`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
