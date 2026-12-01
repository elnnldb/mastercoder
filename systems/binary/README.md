# Binary Master — hardcore bits → formats → delivery track

Become expert at **binary layouts and parsers** in portable C11: endianness,
packing, ABI padding, TLV, ELF64, relocs/symbols, PE + Mach-O sketches,
protobuf-like framing, CRC/hashes, toy disasm, packing *awareness*, coredump
sketches, memory-safety *detection*, fuzz harnesses, and release gates — all
host-runnable (`make test`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/binary
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Bits/bytes/endian](./00-bits-bytes-endian/) | Masks, rotate, bitfields, LE/BE |
| 01 | [Integer packing](./01-integer-layout-packing/) | Fields + sext |
| 02 | [Structs/ABI](./02-structs-abi-padding/) | Padding vs wire |
| 03 | [TLV formats](./03-file-formats-tlv/) | Walk + nest |
| 04 | [ELF64](./04-elf-headers-sections/) | Ehdr + Shdr |
| 05 | [Relocs/symbols](./05-relocs-symbols-sketch/) | Sym + ABS64 |
| 06 | [PE + Mach-O](./06-pe-macho-sketch/) | Light headers |
| 07 | [Serialization](./07-serialization-protobuf-like/) | Varint + LD |
| 08 | [CRC/hashes](./08-checksums-crc-hashes/) | CRC32 + FNV |
| 09 | [Disasm model](./09-disasm-mental-model/) | Toy ISA |
| 10 | [Packing awareness](./10-packing-obfuscation-awareness/) | Heuristics |
| 11 | [Memory images](./11-memory-images-coredump-sketch/) | Segments/notes |
| 12 | [Memory safety](./12-security-memory-safety/) | Detection labs |
| 13 | [XP/fuzz](./13-xp-testing-fuzz-parsers/) | Tables + harness |
| 14 | [Delivery](./14-production-delivery/) | Strip + repro |
| 15 | [Bitwise advanced](./15-bitwise-advanced/) | Branchless + SWAR + packing |

## Rules

- Parse with bounds; never trust lengths.
- No malware writing — packing module is **detection heuristics only**.
- Memory-safety labs detect patterns; they do not teach exploitation.
