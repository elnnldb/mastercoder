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

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** C11 memory model; ThreadSanitizer (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
