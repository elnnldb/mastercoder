# Assembly Master — hardcore track

Become expert at **AArch64 assembly with a C harness** on Apple Silicon: registers → mov/add/cmp/b → AAPCS64 → stack frames → load/store → loops → bit ops → leaf/nonleaf → x86-64 mental model → clang extended asm → NEON sketch → nm/linking → otool/objdump parse → canary awareness → ABI stability → shipping asm in libs — all host-runnable (`make test` on darwin arm64).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/assembly
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [asm-mindset](./00-asm-mindset/) | Registers + AT&T vs Intel |
| 01 | [aarch64-basics](./01-aarch64-basics/) | mov/add/cmp/b in `.S` |
| 02 | [calling-convention](./02-calling-convention-aapcs64/) | Args/return vs C |
| 03 | [stack-frames](./03-stack-frames-locals/) | FP/LR + locals |
| 04 | [load-store](./04-load-store-addressing/) | ldr/str + modes |
| 05 | [branches-loops](./05-branches-loops/) | Loops + selects |
| 06 | [bit-ops](./06-bit-ops-shifts/) | and/orr/eor + shifts |
| 07 | [leaf-vs-nonleaf](./07-leaf-vs-nonleaf/) | LR save discipline |
| 08 | [x86-64 mental](./08-x86-64-mental-model/) | Decode tables in C |
| 09 | [inline-asm](./09-inline-asm-clang/) | Extended asm |
| 10 | [simd-neon](./10-simd-neon-sketch/) | Vector add sketch |
| 11 | [linking-nm](./11-linking-objects-nm/) | Symbols / nm parse |
| 12 | [debugging-asm](./12-debugging-asm/) | otool/objdump parse |
| 13 | [canary awareness](./13-security-stack-canary-awareness/) | Defensive stack model |
| 14 | [abi-stable](./14-production-abi-stable/) | Layout + version gates |
| 15 | [delivery](./15-delivery-asm-in-libs/) | Export asm API |

## Rules

- Prefer **C harness + `.S`**; clang/cc assemble+link.
- Labs must pass on **darwin arm64**.
- x86-64 module teaches via **decode/sim in C** (no requirement to execute x86).
- Security module is **defensive** (canary awareness) — no exploit content.
