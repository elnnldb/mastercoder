# Standards & ABI references — Assembly

Cite primary ABI / ISA docs so calling conventions and encodings can be checked against **authoritative** text.

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-asm-mindset` | [ARM Architecture Reference Manual (Armv8-A)](https://developer.arm.com/documentation/ddi0487/latest); industry register role maps | Register file mental model |
| `01-aarch64-basics` | Arm ARM (A64 instruction set); [Apple as(1) / clang asm](https://developer.apple.com/documentation/xcode) | mov/add/cmp/b |
| `02-calling-convention-aapcs64` | [Procedure Call Standard for the Arm 64-bit Architecture (AAPCS64)](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst); [Apple ARM64 Function Call Guide](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms) | Args x0–x7; return x0; Darwin `_` prefix |
| `03-stack-frames-locals` | AAPCS64 stack discipline; Apple ARM64 ABI | FP/LR save; 16-byte SP align |
| `04-load-store-addressing` | Arm ARM — LDR/STR addressing modes | Base+imm / register offset |
| `05-branches-loops` | Arm ARM — B / B.cond / CBZ | Condition codes |
| `06-bit-ops-shifts` | Arm ARM — logical / shift | AND/ORR/EOR; LSL/LSR/ASR |
| `07-leaf-vs-nonleaf` | AAPCS64 (LR / callee-saved) | Leaf may avoid frame |
| `08-x86-64-mental-model` | [System V AMD64 ABI](https://gitlab.com/x86-psABIs/x86-64-ABI); Intel SDM Vol.2 | Decode tables; no native x86 required |
| `09-inline-asm-clang` | [GCC extended asm](https://gcc.gnu.org/onlinedocs/gcc/Extended-Asm.html) (clang-compatible) | Constraints / clobbers |
| `10-simd-neon-sketch` | Arm ARM — Advanced SIMD (NEON) | Educational vector add |
| `11-linking-objects-nm` | [System V ABI](https://refspecs.linuxbase.org/elf/elf.pdf) (ELF); Mach-O / `nm` man pages | Symbol visibility |
| `12-debugging-asm` | `otool` / `llvm-objdump` docs; DWARF (adjacent) | Parse dump lines in C |
| `13-security-stack-canary-awareness` | Industry practice (stack protectors); CERT C | Defensive model only |
| `14-production-abi-stable` | AAPCS64; Apple ARM64 ABI; SemVer industry | Stable layouts |
| `15-delivery-asm-in-libs` | Mach-O / ELF symbol versioning industry practice | Export surface |

When a row says **industry practice**, document assumptions explicitly in the lab header.
