# Dart Master — hardcore Dart programmer track

Become an **expert production programmer** in Dart: null safety, OOP deep, generics, async/streams/isolates, FFI, SOLID, patterns, FP, XP, **real production failures**, **security**, and **pub.dev delivery**.

This is **Learn-The-Hard-Way**: labs ship as **filled, annotated references**. Study them, run tests green, then **HARD MODE** — wipe the bodies and re-solve blind until green again.

Language track only — **not Flutter** (see [`../../mobile/flutter/`](../../mobile/flutter/) for UI).

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Dart language spec, Effective Dart)

## How to use this (Learn-The-Hard-Way)

Protocol for every lab:

1. **Read** `LESSON.md` (Do This → Explanation → Checkpoint).
2. **Run** `./scripts/run-lab.sh XX-YY` — reference impl should already be **green**.
3. **Study** the lab: WHY / WORKED EXAMPLE / inline comments — predict each line.
4. **Wipe** function bodies (keep signatures + tests).
5. **Reimplement** blind until green; teach it aloud; mark `progress/TRACK.md`.
6. **48h HARD MODE:** redo the hardest lab in the module without looking.

Also:

- One module at a time (skip only if green **and** you can teach it).
- Capstones prove expert level — your rebuilds, not lab copy-paste.

```bash
cd languages/dart
dart --version   # 3.3+ recommended
./scripts/run-lab.sh 00-01
# or: make lab 00-01
```

Exact lab id required (`00-01`, not `1` or `00`).

## Curriculum map

### A — Language floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Null Safety & Types](./00-null-safety/) | Sound null, late, records, typedefs |
| 01 | [OOP Deep](./01-oop-deep/) | Factories, mixins, extensions, sealed |
| 02 | [Generics](./02-generics/) | Bounds, methods, variance, typedefs |
| 03 | [Collections & Iterables](./03-collections/) | List/Map/Set, pipelines, custom Iterable |
| 04 | [Futures & Async](./04-async-futures/) | Combinators, Completer, Zones, timeout |
| 05 | [Streams](./05-streams/) | Single/broadcast, transform, backpressure |
| 06 | [Isolates](./06-isolates/) | Isolate.run, ports, pool, transferables |
| 07 | [Errors & Result](./07-errors/) | Exception vs Error, Result, boundaries |
| 08 | [FFI & Native](./08-ffi/) | Pointer/Struct sketch, arena, safe wrappers |
| 09 | [Metaprogramming](./09-codegen/) | Annotations, codegen, mirrors YAGNI |

### B — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 10 | [Libraries & Packages](./10-libraries/) | Privacy, exports, part/part of |
| 11 | [Architecture & SOLID](./11-architecture-solid/) | Ports, OCP strategy, ISP |
| 12 | [Design Patterns](./12-design-patterns/) | Factory/adapter, observer/command, middleware |
| 13 | [Functional Deep](./13-functional-deep/) | compose/pipe, Option, pure domain |
| 14 | [XP & Testing](./14-xp-testing/) | TDD, refactor, YAGNI |

### C — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 15 | [Production Issues](./15-production-issues/) | Cancel, partial fail, retry, isolate offload |
| 16 | [Toolchain & Pub](./16-toolchain-pub/) | pubspec, AOT/JIT, lints |
| 17 | [Security](./17-security/) | Untrusted parse, caps, no log secrets |
| 18 | [Package Delivery](./18-package-delivery/) | Semver, public API, pub.dev hygiene |

## Capstones

| Project | Proves |
|---------|--------|
| `mini-cli` | Args + errors + exit codes |
| `isolate-pool` | Bounded CPU offload |
| `domain-kit` | SOLID + FP package (no I/O in core) |
| `observability-kit` | Zones + structured errors |
| `http-kit` | Client boundaries + retries |
| `publish-package` | pub.dev-ready library |

## Rules

- Why > trivia. Types encode invariants.
- Effects at the edges. Pure core.
- Expected fail → `Exception` / `Result`; bugs → `Error` / `assert`; logs structured + redacted.
- FFI wrappers need a written safety contract.
- YAGNI until second real use — then pattern.
- Packages: semver + minimal public surface are part of the product.
- Hardcore bar: green twice (study run + blind rebuild), then teach.
