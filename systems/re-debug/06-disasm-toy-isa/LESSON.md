# 06 — Disasm toy ISA

Disasm toy ISA.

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

- `06-01` — Toy ISA decode
- `06-02` — Toy disasm text

```bash
make lab ID=06-01
```

## Checkpoint

1. Opcode nibble?
2. Why format text?

## Standards

- **PRIMARY:** Industry pedagogy; vendor ISA manuals for real decode
- See also track [REFERENCES.md](../REFERENCES.md)
