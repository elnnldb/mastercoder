# 13 — Crash triage

Crash triage.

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

- `13-01` — Crash signature
- `13-02` — Faulting addr class

```bash
make lab ID=13-01
```

## Checkpoint

1. Signature bucket?
2. Fault addr classes?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (crash symbolication pipelines)
- See also track [REFERENCES.md](../REFERENCES.md)
