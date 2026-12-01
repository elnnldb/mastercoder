# 10 — Race / heisenbug


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Race / heisenbug.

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

- `10-01` — Happens-before
- `10-02` — Sched interleave

```bash
make lab ID=10-01
```

## Checkpoint

1. Happens-before?
2. Lost update interleave?

## Standards

- **PRIMARY:** C11 memory model; ThreadSanitizer (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
