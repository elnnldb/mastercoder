# 11 — Time-travel journal


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Time-travel journal.

## Diagram

```text
  bitstream / boxes
       │
       ▼
  parse headers
       │
       ▼
  access units / frames
```

## Labs

- `11-01` — Event journal
- `11-02` — Replay state

```bash
make lab ID=11-01
```

## Checkpoint

1. Record vs replay?
2. Determinism?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (time-travel / replay debuggers)
- See also track [REFERENCES.md](../REFERENCES.md)
