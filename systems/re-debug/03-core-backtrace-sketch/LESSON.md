# 03 — Core / backtrace


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Core / backtrace.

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

- `03-01` — Frame walk
- `03-02` — Core note sketch

```bash
make lab ID=03-01
```

## Checkpoint

1. FP chain?
2. What is PRSTATUS-ish?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ELF core notes; DWARF/.eh_frame unwinding
- See also track [REFERENCES.md](../REFERENCES.md)
