# Hardcore programmer alignment — Assembly

Not “memorize opcodes.” **Predict ABI, stack, and codegen** — AAPCS64 args/returns, frame layout, addressing, leaf vs nonleaf, NEON sketches, and how asm ships inside stable libraries.

## How the pieces fit

```
00 Mindset ──► 01 aarch64 basics ──► 02 AAPCS64 ──► 03 frames
        │              │                 │
        └──── 04 ldr/str ──► 05 loops ──► 06 bits ──► 07 leaf/nonleaf
                              │
                    08 x86 mental ──► 09 inline asm ──► 10 NEON
                              │
              11 nm/link ──► 12 debug parse ──► 13 canary awareness
                              │
                    14 ABI-stable ──► 15 delivery in libs
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Registers / AT&T | 00 | Name roles without looking |
| aarch64 ALU/branch | 01, 05, 06 | Write `.S` that links from C |
| Calling convention | 02, 07 | Args in x0–x7; leaf vs LR save |
| Memory | 03, 04 | Frame + addressing modes |
| Other ISAs | 08 | Decode x86 enough to read dumps |
| Toolchain | 09, 11, 12 | Inline asm; nm; otool/objdump parse |
| Security | 13 | Canary slot awareness (defensive) |
| Production | 14, 15 | Stable ABI + exported asm API |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Hot path | Wrong callee-saved → corrupt | 02, 07 |
| Microkernel glue | Misaligned SP → fault | 03 |
| Codec kernel | Scalar when NEON fits | 10 |
| Shared lib | Accidental symbol rename | 11, 15 |
| Crash triage | Can't read disassembly | 08, 12 |
| Stack smash | No size discipline | 13 |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab ID=XX-YY` | Build + run one lab (C + optional `.S`) |
| `./scripts/run-lab.sh XX-YY` | Same |
| `make test` | All module labs |
| `make list` | Lab IDs |

Lab ids are exactly `XX-YY` (e.g. `00-01`). Target: **darwin arm64**.

## Capstones

See [`projects/README.md`](./projects/README.md).
