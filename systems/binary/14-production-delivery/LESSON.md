# 14 — Production delivery

Shipping unstripped binaries leaks symbols and bloats artifacts; non-reproducible builds break “did we ship what we built?” audits. Release gates that check for `.symtab` and matching content hashes catch both before customers do.

## Mental model

Release image ≠ debug image. Strip symbol tables for delivery; hash normalized bytes so two clean builds compare equal.

## Diagram

```text
  Section types (sketch):
    dbg build:  [PROGBITS, SYMTAB=2, …]  → release_ok? NO
    rel build:  [PROGBITS, …, NOBITS]    → release_ok? YES (no SYMTAB)

  Repro:
    inputs ──► build ──► artifact bytes ──► FNV-ish content hash
         │                                      │
         └──────────── same inputs ─────────────┘
                        hashes must match

  strip / --gc-sections / SOURCE_DATE_EPOCH … (real pipelines)
       sketched here only as checksum equality
```

## Labs

- `14-01` — Symtab presence / strip check (`lab_14_01_strip_symbols_check.c`)
- `14-02` — Reproducible artifact checksum (`lab_14_02_repro_build_checksum.c`)

```bash
make lab ID=14-01
```

`SHT_SYMTAB == 2` flags a non-release sketch. Repro match requires equal length and equal hash.

## Common mistakes

Stripping then wondering why backtraces are empty without separate debug packages; hashing timestamps embedded in the binary; comparing builds across different optimization flags and calling it “non-repro toolchain” without normalizing.

## Checkpoint

1. Why strip (or omit) symtab from release artifacts?
2. What must match for two artifacts to count as reproducible here?
3. Why is presence of `SHT_SYMTAB` a delivery smell rather than a compile error?
4. How does a content hash differ from “same git commit” as a ship gate?
5. What still needs a separate debug package after strip?

## Standards

- **PRIMARY:** Industry practice (binary delivery hygiene)
- See also track [REFERENCES.md](../REFERENCES.md)
