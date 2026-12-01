# 01 — Integer layout / packing

Protocol headers and ISA immediates pack multiple fields into one word. Decode with the wrong width or skip sign-extend and you accept a “version 255” or jump to address `-1` — classic interoperability and crash bugs that only show up against a peer that packs correctly.

## Mental model

Layout is a contract: which bits mean version, type, flags. Narrow signed fields must be sign-extended before use as `int`.

## Diagram

```text
  Packed u32 (lab layout):
  |31······24|23······16|15··············0|
  |   ver    |   type   |     flags       |

  make_pack(ver,type,flags) =
      (ver << 24) | (type << 16) | flags

  Sign-extend 12-bit field to int32:
    raw &= 0xFFF
    if (raw & 0x800)  →  raw | ~0xFFF   (set upper bits)
    else              →  raw as positive

  Examples: 0x001 → +1 ; 0x800 → -2048 ; 0xFFF → -1
```

## Labs

- `01-01` — Pack / unpack ver|type|flags (`lab_01_01_packed_fields.c`)
- `01-02` — 12-bit signed → int32 (`lab_01_02_sign_extend.c`)

```bash
make lab ID=01-01
```

Draw the bit ranges before coding. Mask before shift when decoding; mask after when encoding.

## Common mistakes

Shifting without masking the field width; treating a high bit as data instead of sign; using arithmetic `>>` on unsigned by accident; packing flags into the wrong half-word.

## Checkpoint

1. How do you pack `ver|type|flags` into one `uint32_t` for this module’s layout?
2. What is `sext12(0xFFF)` and why?
3. Why must you `& 0xFFF` before testing the sign bit on a 12-bit field?
4. If `ver` is only 8 bits, what goes wrong if you OR it without masking when the source is wider?
5. Where does a missed sign-extend show up first — compare, address calc, or wire dump?

## Standards

- **PRIMARY:** ISO/IEC 9899 (C); platform ABI
- See also track [REFERENCES.md](../REFERENCES.md)
