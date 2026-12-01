# 05 — Relocs / symbols sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Linkers fail in prod when a relocation target is wrong: ABS fixups that skip addends, or symbol bind/type packed wrong in `st_info`, produce “works until ASLR” crashes and mysterious NULL jumps after strip. This module sketches the bookkeeping — not a real `ld`.

## Mental model

Symbols name values; relocations say “patch this place using that symbol.” Bind lives in the high nibble of `st_info`.

## Diagram

```text
  Symtab row (sketch):
  ┌ name_idx │ st_info │ st_value │ st_size ┐
               │
               ├─ bind = st_info >> 4   (LOCAL/GLOBAL/WEAK…)
               └─ type = st_info & 0xf  (NOTYPE/FUNC/OBJECT…)

  ABS64 apply (sketch):
    patch site ← S + A
      S = symbol st_value
      A = reloc addend

  File bytes ──► reloc entry (offset, sym_idx, type, addend)
                      │
                      ▼
                 write 8-byte absolute at offset
```

## Labs

- `05-01` — Symtab bind/type from `st_info` (`lab_05_01_symtab_sketch.c`)
- `05-02` — ABS64 reloc apply (`lab_05_02_reloc_apply_sketch.c`)

```bash
make lab ID=05-01
```

Encode/decode `st_info` with shifts; apply ABS64 as `S + A` into a mutable image buffer.

## Common mistakes

Swapping bind/type nibbles; treating addend as optional when the formula needs it; writing 4 bytes for a 64-bit absolute; confusing file offset with virtual address in real ELF (out of scope here — sketch only).

## Checkpoint

1. Where is bind encoded in `st_info`?
2. What is the ABS64 sketch formula (`S`, `A`)?
3. Why can a wrong bind (LOCAL vs GLOBAL) break linking even if `st_value` looks right?
4. What happens if the reloc write ignores the addend?
5. Why does this module carry a FIDELITY banner?

## Standards

- **PRIMARY:** System V ABI (ELF relocations & symbols)
- See also track [REFERENCES.md](../REFERENCES.md)
