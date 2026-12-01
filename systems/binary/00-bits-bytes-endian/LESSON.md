# 00 — Bits / bytes / endian

Masks, shifts, rotates, bitfields, and explicit endian loads.

## Labs

- `00-01` — Bit ops (set/clear/toggle/test)
- `00-02` — Endian load
- `00-03` — Rotate / popcount / CLZ / bswap
- `00-04` — Extract / deposit + flag packing

```bash
make lab ID=00-01
```

## Checkpoint

1. Why prefer explicit loads over cast?
2. LE vs BE for 0x01020304?
3. How do you extract bits `[hi:lo]` with a mask?

## Standards

- **PRIMARY:** Network byte order (Internet practice); IEEE 754 for floats
- See also track [REFERENCES.md](../REFERENCES.md)
