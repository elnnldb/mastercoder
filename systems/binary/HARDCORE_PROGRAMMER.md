# Hardcore Programmer — Binary alignment map

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Bitwise ops, endian, padding, ELF/PE/Mach-O headers |
| Failure-first | Truncated TLV, bad magic, fuzz mutations |
| Ownership | Explicit encode/decode — no struct casts on wire |
| Testability | Golden vectors, table-driven, fuzz harness |
| Delivery | Symtab strip check, repro hash |
| Security | Overflow/canary *detection*; packing *heuristics* |

## Non-goals

- Writing packers/malware
- Exploitation beyond recognizing unsafe patterns
- Full production linkers/loaders
