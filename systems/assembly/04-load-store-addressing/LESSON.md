# 04 — Load/store & addressing

## Mental model

```
C calls into .S under AAPCS64; registers and stack are the ABI contract.
```

## Rules that matter

1. Trace registers on paper before changing code.
2. Keep SP 16-byte aligned across calls.
3. Darwin C symbols need `_` in `.S`.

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

- `04-01` — ldr/str word
- `04-02` — Addressing modes

```bash
make lab ID=04-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which registers carry the first two integer args?
2. What must a nonleaf function preserve about LR?
3. Why does Darwin decorate C symbols with `_`?

## Standards

- **PRIMARY:** Arm ARM — LDR/STR addressing modes
- See also track [REFERENCES.md](../REFERENCES.md)
