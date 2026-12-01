# 00 — Embedded mindset

If you cannot picture flash vs RAM vs stack and why `volatile` exists, you do not
own bare-metal yet. In production, a stack overflow that only hits under ISR nesting
or a compiler-elided MMIO poll under `-O2` shows up as “random” freezes weeks after
ship — not as a clean assert in the lab.

## Mental model

```
Flash (code + const) → CPU fetches instructions
RAM   (data + heap + stack) → mutates at runtime
MMIO  (peripheral registers) → side effects on every access
```

## Rules that matter

1. **Stack** is finite and shared with ISRs — deep recursion is a bomb.
2. **`volatile`** tells the compiler the value may change outside the abstract machine.
3. Prefer **masks** over bitfields for portable register code (bitfield ABI is implementation-defined).
4. Const data can live in flash; mutable globals live in RAM (.data/.bss).

## Diagram

```text
  MCU address space (typical Cortex-M sketch)

  HIGH  ┌─────────────────────┐
        │  Stack ↓ grows down │  ← ISR frames share this
        ├─────────────────────┤
        │  .bss / .data (RAM) │  ← mutable globals, heap↑
        ├─────────────────────┤
        │  MMIO peripherals   │  ← every load/store has side effects
        ├─────────────────────┤
        │  Flash: code+.rodata│  ← execute + const
  LOW   └─────────────────────┘

  Compiler without volatile on STATUS:
    while (!(STATUS & READY)) {}  →  may load once, loop forever
```

## Labs

- `00-01` — Flash / RAM / stack mental model (`lab_00_01_flash_ram_stack.c`)
- `00-02` — Volatile + bit masks vs bitfields (`lab_00_02_volatile_bitmasks.c`)

```bash
make lab ID=00-01
```

## Checkpoint

1. Why is a non-volatile MMIO read-modify-write dangerous under `-O2`?
2. Where does an automatic array live, and who else shares that region?
3. Why might a bitfield write touch neighboring fields?
4. What lives in flash vs RAM for a `const` table versus a mutable global?
5. Why prefer explicit masks over C bitfields for portable register drivers?

## Standards

- **PRIMARY:** ISO/IEC 9899 (C); industry MCU practice
- See also track [REFERENCES.md](../REFERENCES.md)
