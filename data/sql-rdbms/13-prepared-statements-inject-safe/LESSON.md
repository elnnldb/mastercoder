# 13 — Prepared statements (inject-safe)

Host-testable SQL/RDBMS **mental models** (no live Postgres required).
Industry vocabulary from Postgres docs and ANSI SQL/isolation.

**Safety:** DEFENSE ONLY — parameterize / reject concat. No SQLi attack recipes.

## Mental model

Defense: parameterize queries; reject string-concatenated SQL built from untrusted input.

## Diagram

```text
  SAFE:  prepare("... WHERE id = $1") + bind(params)
  UNSAFE: "... WHERE id = " + user_input  -> REJECT
```

## Labs

- `13-01` — Parameterize (`lab_13_01_parameterize`)
- `13-02` — Concat reject (`lab_13_02_concat_reject`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep host-testable sketches (no live Postgres / no exploit kits)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md) and domain docs for this module
