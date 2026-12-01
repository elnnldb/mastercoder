# 15 — Bitwise advanced

Hot paths that branch on every flag pay mispredict taxes; protocol headers that waste a word per field bloat caches and atomics. Branchless select, SWAR byte ops, and dense header packing show up in codecs, kernels, and lock-free flags — get them wrong and you ship subtle wrap bugs that only fail under load.

## Mental model

Mask select replaces `cond ? a : b`. SWAR treats a word as parallel lanes. Dense packs keep related fields in one atomic word / one wire dword.

## Diagram

```text
  Branchless select:
    mask = 0 - (cond != 0)     → 0x00000000 or 0xFFFFFFFF
    result = (mask & a) | (~mask & b)

  abs branchless:
    m = x >> 31                # arithmetic → all-ones if neg
    (x ^ m) - m

  SWAR inc each byte:
    v + 0x01010101             # four +1 lanes (watch carry between bytes)

  Dense hdr word:
  |31··28|27··24|23····16|15············0|
  | ver4 | type4| flags8 |     seq16     |
```

## Labs

- `15-01` — Branchless select + SWAR sketches (`lab_15_01_branchless_swar.c`)
- `15-02` — Dense flag / multi-field packing (`lab_15_02_flag_packing.c`)

```bash
make lab ID=15-01
```

Prove masks are all-ones or zero. Mask fields on pack; mask on unpack. Mind SWAR carry between lanes.

## Common mistakes

Using logical `!cond` masks that are only `0/1` instead of all-ones; ignoring SWAR cross-byte carry; packing without masking `ver`/`type` widths; claiming branchless is always faster without measuring.

## Checkpoint

1. How does `(mask & a) | (~mask & b)` select without a branch when `mask` is 0 or all-ones?
2. Why pack related flags into one word for atomics / wire formats?
3. What goes wrong in SWAR byte increment if a lane is `0xFF`?
4. For the dense header, which bits hold `seq`, and what mask extracts them?
5. When is a branch actually clearer/safer than a clever mask?

## Standards

- **PRIMARY:** ISO/IEC 9899 (C bitwise); IEEE 754
- See also track [REFERENCES.md](../REFERENCES.md)
