# 02 — Debugger mental model

Debugger mental model.

## Diagram

```text
  failure symptom
       │
       ▼
  reproduce + capture (log / core / bt)
       │
       ▼
  narrow → fix → regression check
```

## Labs

- `02-01` — Breakpoint table
- `02-02` — Step state machine

```bash
make lab ID=02-01
```

## Checkpoint

1. BP as data?
2. Step vs continue?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** DWARF Debugging Information Format; debugger docs
- See also track [REFERENCES.md](../REFERENCES.md)
