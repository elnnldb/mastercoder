# 00 — Bits / bytes / endian

A firmware update that “looks fine” on x86 can brick an ARM device when someone casts a `uint32_t*` onto a wire buffer. Endian and bitfield bugs are silent until the wrong host reads the packet — then flags flip, lengths explode, and checksums disagree with every peer.

## Mental model

Words are bit arrays. Masks and shifts are the API; host endianness is irrelevant if you load/store fields explicitly.

## Diagram

```text
  Bit index (lsb=0):  31        16 15         0
                      |----------|--|----------|
  Word example:       |  opcode  |f |   imm    |

  Bytes on wire for 0x01020304:
    LE memory: [01][02][03][04]  → load_le32 = 0x04030201
    BE memory: [01][02][03][04]  → load_be32 = 0x01020304

  Extract [hi:lo]:  (v >> lo) & ((1u << (hi-lo+1)) - 1)
  Deposit field:    clear mask at lo, OR (field << lo)
```

## Labs

- `00-01` — Bit ops: set / clear / toggle / test (`lab_00_01_bit_ops.c`)
- `00-02` — Explicit LE/BE u32 loads (`lab_00_02_endian_load.c`)
- `00-03` — Rotate, popcount, CLZ, bswap (`lab_00_03_rotate_popcount.c`)
- `00-04` — Extract / deposit + flag packing (`lab_00_04_bitfield_extract_deposit.c`)

```bash
make lab ID=00-01
```

Study filled labs first. Prefer shifts over pointer casts. After green: wipe bodies, wait 48h, re-implement blind.

## Common mistakes

Casting `uint32_t*` onto unaligned / foreign-endian bytes; off-by-one in rotate masks; forgetting `width==32` mask edge case; mixing bit index with byte index.

## Checkpoint

1. Why prefer explicit endian loads over casting a host pointer onto the buffer?
2. For bytes `{0x01,0x02,0x03,0x04}`, what are `load_le32` and `load_be32`?
3. How do you extract bits `[hi:lo]` with a shift and mask?
4. What does `rotl32` do differently from a plain left shift when bits spill off the top?
5. When packing flags into one word, why clear the destination field before OR-ing the new bits?

## Standards

- **PRIMARY:** Network byte order (Internet practice); IEEE 754 for floats
- See also track [REFERENCES.md](../REFERENCES.md)
