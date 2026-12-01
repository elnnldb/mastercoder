# 13 — Stack canary awareness (defensive)

## Mental model

```
C calls into .S under AAPCS64; registers and stack are the ABI contract.
```

## Rules that matter

1. Model canaries defensively — never build overflows.
2. Enforce length caps before copies.
3. Treat smashed frames as abort, not recover-and-continue.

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

- `13-01` — Canary slot model
- `13-02` — Bounds reject

```bash
make lab ID=13-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which registers carry the first two integer args?
2. What must a nonleaf function preserve about LR?
3. Why does Darwin decorate C symbols with `_`?

## Standards

- **PRIMARY:** Industry stack-protector practice; CERT C
- See also track [REFERENCES.md](../REFERENCES.md)
