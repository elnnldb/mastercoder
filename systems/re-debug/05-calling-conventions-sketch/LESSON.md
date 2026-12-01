# 05 — Calling conventions


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Calling conventions.

## Diagram

```text
  caller                    callee
    │  args in regs / stack   │
    │────────────────────────►│
    │  save FP/LR, locals     │
    │  compute                │
    │◄────────────────────────│
    │  return value in reg    │
```

## Labs

- `05-01` — Arg slots
- `05-02` — Stack frame layout

```bash
make lab ID=05-01
```

## Checkpoint

1. Reg vs stack args?
2. Local offsets?

## Standards

- **PRIMARY:** System V AMD64 ABI; ARM AAPCS64
- See also track [REFERENCES.md](../REFERENCES.md)
