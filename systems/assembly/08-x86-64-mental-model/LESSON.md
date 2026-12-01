# 08 — x86-64 mental model

## Mental model

```
C calls into .S under AAPCS64; registers and stack are the ABI contract.
```

## Rules that matter

1. Teach x86 via tables when you cannot run x86 on arm.
2. REX.W widens to 64-bit; ModRM encodes reg/rm.
3. Syscall ABI differs from AAPCS64 — do not mix.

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

- `08-01` — REX/ModRM decode
- `08-02` — Mov-imm sim

```bash
make lab ID=08-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which registers carry the first two integer args?
2. What must a nonleaf function preserve about LR?
3. Why does Darwin decorate C symbols with `_`?

## Standards

- **PRIMARY:** System V AMD64 ABI; Intel SDM Vol.2
- See also track [REFERENCES.md](../REFERENCES.md)
