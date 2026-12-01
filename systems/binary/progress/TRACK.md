# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Bits / bytes / endian
- [ ] 00-01 Bit ops (set/clear/toggle/test)
- [ ] 00-02 Endian load
- [ ] 00-03 Rotate / popcount / CLZ / bswap
- [ ] 00-04 Extract / deposit + flag packing

## 01 — Integer layout / packing
- [ ] 01-01 Packed fields
- [ ] 01-02 Sign extend

## 02 — Structs / ABI padding
- [ ] 02-01 Padding offsets
- [ ] 02-02 Wire layout

## 03 — File formats / TLV
- [ ] 03-01 TLV walk
- [ ] 03-02 Nested TLV

## 04 — ELF headers / sections
- [ ] 04-01 ELF64 Ehdr
- [ ] 04-02 Section headers

## 05 — Relocs / symbols sketch
- [ ] 05-01 Symtab
- [ ] 05-02 Reloc apply

## 06 — PE + Mach-O sketch
- [ ] 06-01 PE DOS/NT
- [ ] 06-02 Mach-O header

## 07 — Serialization (protobuf-like)
- [ ] 07-01 Varint
- [ ] 07-02 Len-delim

## 08 — Checksums / CRC / hashes
- [ ] 08-01 CRC32
- [ ] 08-02 FNV-1a

## 09 — Disasm mental model
- [ ] 09-01 ISA decode
- [ ] 09-02 Disasm text

## 10 — Packing awareness
- [ ] 10-01 Entropy
- [ ] 10-02 Import heuristic

## 11 — Memory images / coredump
- [ ] 11-01 Segment map
- [ ] 11-02 Note sketch

## 12 — Memory safety (detection)
- [ ] 12-01 Overflow detect
- [ ] 12-02 Canary check

## 13 — XP testing / fuzz parsers
- [ ] 13-01 Table-driven
- [ ] 13-02 Fuzz harness

## 14 — Production delivery
- [ ] 14-01 Strip check
- [ ] 14-02 Repro checksum

## 15 — Bitwise advanced
- [ ] 15-01 Branchless select + SWAR
- [ ] 15-02 Dense flag packing

- [ ] tlv-toolkit
- [ ] elf64-inspector
- [ ] pe-macho-sniffer
- [ ] protobuf-lite
- [ ] toy-disassembler
- [ ] release-gate
