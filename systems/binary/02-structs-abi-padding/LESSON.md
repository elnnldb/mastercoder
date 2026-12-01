# 02 — Structs / ABI padding

Ship a C struct over the network and one peer’s `sizeof` is 12 while another’s is 8 after field reorder — or the compiler inserts padding you never serialized. Production break: “works on my laptop” packet layouts that corrupt every other architecture’s reader.

## Mental model

ABI padding is for the CPU; wire layout is a byte recipe. Never cast a host struct onto a packet.

## Diagram

```text
  padded_t { uint8_t a; uint32_t b; uint8_t c; }  (typical SysV):

  offset: 0   1 2 3 4······7 8  9 10 11
          [a][pad····][   b    ][c][pad··]
  sizeof >= 12   offsetof(b) == 4

  Reordered packedish_t { a, c, b }:
  [a][c][pad][pad][   b    ]   sizeof == 8

  Wire record (manual, LE): id(1) | len(2) | value(4)  → always 7 bytes
  encode field-by-field — no struct overlay
```

## Labs

- `02-01` — Measure padding offsets / sizeof (`lab_02_01_padding_offsets.c`)
- `02-02` — Manual encode/decode wire record (`lab_02_02_manual_wire_layout.c`)

```bash
make lab ID=02-01
```

Use `offsetof` / `sizeof` to see padding; then serialize bytes explicitly in `02-02`.

## Common mistakes

`memcpy` of a struct as “the packet”; assuming `#pragma pack` is portable ABI; forgetting trailing padding for array alignment; writing BE fields with LE shifts.

## Checkpoint

1. Why is `sizeof(padded_t)` typically ≥ 12 on SysV-like ABIs?
2. Why not cast structs onto packets for interchange?
3. How does reordering fields to `{a,c,b}` change sizeof, and why?
4. In manual wire layout, what fails first if `max < 7` on encode?
5. Who owns endianness — the ABI struct or your encode helpers?

## Standards

- **PRIMARY:** System V ABI / AAPCS (struct layout)
- See also track [REFERENCES.md](../REFERENCES.md)
