# 08 — Syscall trace sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Syscall trace sketch.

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

- `08-01` — Parse syscall line
- `08-02` — Syscall histogram

```bash
make lab ID=08-01
```

## Checkpoint

1. Parse fake line?
2. Histogram use?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Linux ptrace(2)/strace
- See also track [REFERENCES.md](../REFERENCES.md)
