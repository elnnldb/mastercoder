# 07 — Static vs dynamic

Static vs dynamic.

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

- `07-01` — Static reachability
- `07-02` — Dynamic coverage

```bash
make lab ID=07-01
```

## Checkpoint

1. CFG reachability?
2. Coverage bitmap?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (static vs dynamic analysis)
- See also track [REFERENCES.md](../REFERENCES.md)
