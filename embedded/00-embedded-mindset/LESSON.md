# 00 — Embedded mindset

If you cannot picture flash vs RAM vs stack and why `volatile` exists, you do not
own bare-metal yet.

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

## Labs

- `00-01` — Flash / RAM / stack mental model
- `00-02` — Volatile + bit masks vs bitfields

```bash
make lab ID=00-01
```

## Checkpoint

1. Why is a non-volatile MMIO read-modify-write dangerous under `-O2`?
2. Where does an automatic array live?
3. Why might a bitfield write touch neighboring fields?

## Standards

- **PRIMARY:** ISO/IEC 9899 (C); industry MCU practice
- See also track [REFERENCES.md](../REFERENCES.md)
