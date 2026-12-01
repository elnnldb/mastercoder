# 00 — Assembly mindset

## Mental model

```
C calls into .S under AAPCS64; registers and stack are the ABI contract.
```

## Rules that matter

1. GPRs are the working set; memory is slow.
2. AT&T puts destination last; Intel puts destination first.
3. Roles (arg/return/callee-saved) beat mnemonic trivia.

## Diagram

```text
  source / IR
       │
       ▼
  isa instructions
       │
       ▼
  CPU pipeline / regs
```

## Labs

- `00-01` — Register roles
- `00-02` — AT&T vs Intel names

```bash
make lab ID=00-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Which registers carry the first two integer args?
2. What must a nonleaf function preserve about LR?
3. Why does Darwin decorate C symbols with `_`?

## Standards

- **PRIMARY:** Arm Architecture Reference Manual (Armv8-A) — register file
- See also track [REFERENCES.md](../REFERENCES.md)
