# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Binary

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-bits-bytes-endian` | Internet “network byte order” practice / IANA; [IEEE 754](https://standards.ieee.org/ieee/754/) (floats) | Endianness + float bits |
| `01-integer-layout-packing` | [ISO/IEC 9899](https://www.iso.org/standard/74528.html) (C); platform ABI | Integer widths / packing |
| `02-structs-abi-padding` | [System V ABI](https://refspecs.linuxfoundation.org/elf/x86_64-abi-0.99.pdf); ARM AAPCS | Struct layout / padding |
| `03-file-formats-tlv` | [ITU-T X.690](https://www.itu.int/rec/T-REC-X.690) (ASN.1 BER/DER TLV) | Generic TLV patterns |
| `04-elf-headers-sections` | [TIS / System V ELF](https://refspecs.linuxfoundation.org/elf/elf.pdf) | ELF headers & sections |
| `05-relocs-symbols-sketch` | System V ABI (relocations + symbol table) | Link-time fixups |
| `06-pe-macho-sketch` | [Microsoft PE/COFF](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format); Apple Mach-O | PE and Mach-O sketches |
| `07-serialization-protobuf-like` | [Protocol Buffers Encoding](https://protobuf.dev/programming-guides/encoding/) (Google; not RFC) | Wire types / varints |
| `08-checksums-crc-hashes` | CRC (ISO/IEC 13239 / ITU-T V.42 family); [FIPS 180-4](https://csrc.nist.gov/publications/detail/fips/180/4/final); [RFC 1321](https://datatracker.ietf.org/doc/html/rfc1321) (MD5 legacy) | Integrity checks |
| `09-disasm-mental-model` | Intel SDM / ARM Architecture Reference Manual (vendor) | ISA decode |
| `10-packing-obfuscation-awareness` | Industry practice (defensive awareness) | No primary RFC |
| `11-memory-images-coredump-sketch` | ELF core notes (System V); OS core dump formats | Memory image layouts |
| `12-security-memory-safety` | CERT C / industry secure coding; C language rules (ISO/IEC 9899) | Memory-safety hygiene |
| `13-xp-testing-fuzz-parsers` | Industry practice (coverage-guided fuzzing) | Parser robustness |
| `14-production-delivery` | Industry practice (strip, reproducible artifacts) | Artifact delivery |
| `15-bitwise-advanced` | ISO/IEC 9899 (C); IEEE 754 | Advanced bitwise ops |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
