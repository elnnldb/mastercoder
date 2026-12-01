# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Reverse engineering & debugging

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-debug-mindset` | Industry practice (scientific debugging) | Hypothesis-driven triage |
| `01-assert-logging-breadcrumbs` | ISO/IEC 9899 `assert`; industry structured logging | Breadcrumbs vs noise |
| `02-debugger-mental-model` | [DWARF Debugging Information Format](https://dwarfstd.org/); GDB/LLDB docs | Breakpoints / DWARF |
| `03-core-backtrace-sketch` | ELF core notes; OS core dump formats; DWARF / `.eh_frame` unwinding | Post-mortem stacks |
| `04-symbols-maps` | ELF symbol table (System V ABI); linker map files (industry) | Addr → symbol |
| `05-calling-conventions-sketch` | System V AMD64 ABI; Microsoft x64; ARM AAPCS64 | Args / return / callee-saved |
| `06-disasm-toy-isa` | Industry practice (toy ISA pedagogy); vendor ISA manuals for real decode | Instruction semantics |
| `07-static-vs-dynamic` | Industry practice (static analysis vs dynamic instrumentation) | Tradeoffs |
| `08-strace-syscall-trace-sketch` | Linux `ptrace(2)` / `strace` | Syscall traces |
| `09-heap-corruption-detect` | Industry practice (ASan / heap canaries); allocator docs | Detect overrun/UAF |
| `10-race-heisenbug-sketch` | C11/C++11 memory model; ThreadSanitizer (industry) | Race detection |
| `11-time-travel-journal-sketch` | Industry practice (RR / TTD-style journals) | Deterministic replay concepts |
| `12-xp-bisect-harness` | Industry practice (`git bisect` workflow) | Fault isolation |
| `13-production-crash-triage` | Industry practice (symbolicated crash pipelines) | Field crashes |
| `14-security-safe-re-scope` | Industry practice + authorization/policy; authorized RE only | Scope & ethics — not a wire RFC |
| `15-delivery-debug-info-strip` | ELF/DWARF split debug; industry strip/release practice | Ship without leaking too much |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
