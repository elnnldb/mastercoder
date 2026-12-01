# RE & Debug Master — hardcore track

Become expert at **debugging and educational reverse engineering** in portable C11: mindset, asserts/breadcrumbs, debugger state machines, backtraces, symbols/maps, calling conventions, toy disasm, static vs dynamic, fake syscall logs, heap *detection*, race sketches, record/replay, bisect XP, crash triage, safe RE scope, and strip/build-id — all host-runnable (`make test`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/re-debug
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Debug mindset](./00-debug-mindset/) | Minimize + hypotheses |
| 01 | [Assert/breadcrumbs](./01-assert-logging-breadcrumbs/) | Contracts + ring |
| 02 | [Debugger model](./02-debugger-mental-model/) | BP + SM |
| 03 | [Backtrace/core](./03-core-backtrace-sketch/) | Frames + notes |
| 04 | [Symbols/maps](./04-symbols-maps/) | Lookup + maps |
| 05 | [Call conventions](./05-calling-conventions-sketch/) | Args + frames |
| 06 | [Toy disasm](./06-disasm-toy-isa/) | Decode + text |
| 07 | [Static vs dynamic](./07-static-vs-dynamic/) | CFG + coverage |
| 08 | [Syscall trace](./08-strace-syscall-trace-sketch/) | Fake strace |
| 09 | [Heap detect](./09-heap-corruption-detect/) | Canary + DF |
| 10 | [Races](./10-race-heisenbug-sketch/) | HB + interleave |
| 11 | [Journal](./11-time-travel-journal-sketch/) | Record/replay |
| 12 | [Bisect XP](./12-xp-bisect-harness/) | Bisect + tables |
| 13 | [Crash triage](./13-production-crash-triage/) | Sig + class |
| 14 | [Safe RE scope](./14-security-safe-re-scope/) | Policy + redact |
| 15 | [Strip/delivery](./15-delivery-debug-info-strip/) | Symtab + build-id |

## Rules

- RE labs use **toy binaries you build** or synthetic blobs.
- NO malware writing; NO cracking commercial software.
- Only your code, appropriately licensed OSS, or explicitly authorized targets.
