# 16 — Toolchain & delivery

Linker scripts place sections; map files prove it. Ship checksummed, versioned
artifacts. A “works on my machine” ELF that overflows RAM by 200 bytes fails at
customer flash — and without a map/CI gate you only learn after the brick report.

## Mental model

Compile → link (script + map) → objcopy/hex → sign/checksum → release store.
Map files show who ate flash/RAM; version metadata must match the binary you ship.
Reproducible flags and pinned toolchains keep field bisects honest.

## Diagram

```text
  source .c → cc → .o ─┐
                       ├→ ld (linker.ld) → .elf → objcopy → .bin/.hex
  startup + libs .a ───┘         │
                                 ▼
                              .map
                    FLASH: .text .rodata …
                    RAM:   .data .bss  stack heap

  Release artifact
  app-1.2.3.bin + SHA256 + version.json
       │
       ▼
  factory / OTA must verify checksum before program

  Bad: ship unmapped ELF; RAM overflow caught only on reset loop
```

## Labs

- `16-01` — Linker map mental model (`lab_16_01_map_parse.c`)
- `16-02` — Artifact checksums + versioning (`lab_16_02_artifact_version.c`)

```bash
make lab ID=16-01
```

## Checkpoint

1. What does a linker map file tell you that `ls -l firmware.elf` does not?
2. Why pin toolchain versions for firmware CI releases?
3. What should accompany a shipped `.bin` besides the raw image bytes?
4. How do `.data` and `.bss` differ in flash occupancy at rest?
5. Where do stack/heap limits usually appear in the link story?

## Standards

- **PRIMARY:** Industry practice (embedded toolchain/CI)
- See also track [REFERENCES.md](../REFERENCES.md)
