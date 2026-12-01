# Rust Master — hardcore Rust programmer track

Become an **expert production programmer** in Rust: ownership, lifetimes, traits, async, unsafe/FFI, SOLID-via-traits, patterns, FP, XP, **real production failures**, **security**, and **crates.io delivery**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md) ← **read this**
- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Rust Reference, Nomicon, RFCs)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind. Mark TRACK only when you can *teach* the lab.

1. One module at a time.
2. `LESSON.md` → read lab (impl + comments) → `./scripts/run-lab.sh XX-YY` → re-type from memory.
3. Track in `progress/TRACK.md` (`./scripts/progress.sh`). Re-do hard labs blind after 48h.
4. Capstones in [`projects/`](./projects/) prove expert level.

```bash
cd rustmaster
rustc --version   # 1.75+ recommended
./scripts/run-lab.sh 00-01   # or: make lab 00-01  |  cargo lab 00-01
./scripts/progress.sh        # or: make progress
cargo test --workspace
```

## Curriculum map

### A — Language floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ownership & Borrowing](./00-ownership/) | Move, borrow, Copy/Clone, slices |
| 01 | [Lifetimes](./01-lifetimes/) | Elision, HRTB, `'static` |
| 02 | [Types & Traits](./02-types-traits/) | Generics, dyn, associated types, GATs |
| 03 | [Smart Pointers](./03-smart-pointers/) | Box, Rc/Arc, Cell/RefCell, OnceLock |
| 04 | [Enums & Patterns](./04-enums-patterns/) | Exhaustiveness, guards, `!` |
| 05 | [Collections & Iterators](./05-collections-iterators/) | Vec/HashMap, adapters, custom Iterator |
| 06 | [Error Handling](./06-error-handling/) | Typed errors, source chain, boundaries |
| 07 | [Macros](./07-macros/) | `macro_rules!`, TT muncher, derive sketch |

### B — Concurrency & systems

| # | Module | Outcome |
|---|--------|---------|
| 08 | [Concurrency](./08-concurrency/) | Send/Sync, Mutex, channels, atomics |
| 09 | [Async](./09-async/) | Future, Pin, cancel, async pool |
| 10 | [Unsafe & FFI](./10-unsafe-ffi/) | Sound wrappers, invariants, `extern "C"` |

### C — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 11 | [Architecture & SOLID](./11-architecture-solid/) | Ports/adapters, OCP, ISP |
| 12 | [Design Patterns](./12-design-patterns/) | Newtype, typestate, middleware |
| 13 | [Functional Deep](./13-functional-deep/) | compose/pipe, combinators, pure domain |
| 14 | [XP & Testing](./14-xp-testing/) | TDD, refactor, YAGNI |

### D — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 15 | [Production Issues](./15-production-issues/) | Cancel, partial failure, retry, hot path |
| 16 | [Toolchain & Cargo](./16-toolchain-cargo/) | Features, build.rs, LTO/profiles |
| 17 | [Security](./17-security/) | Untrusted input, DoS bounds, secrets |
| 18 | [Crate Delivery](./18-crate-delivery/) | Semver, public API, manifest hygiene |

## Capstones

| Project | Proves |
|---------|--------|
| `mini-runtime` | Async executor basics |
| `lockfree-queue` | Concurrent DS |
| `cli-kit` | Production CLI |
| `domain-kit` | SOLID + FP package |
| `observability-kit` | tracing + errors |
| `publish-crate` | crates.io-ready library |

## Rules

- Why > trivia. Types encode invariants.
- Effects at the edges. Pure core.
- Expected fail → `Result`; bugs → `panic!` / `unreachable!`; logs structured + redacted.
- `unsafe` needs a written safety contract.
- YAGNI until second real use — then pattern.
- Libraries: semver + minimal `pub` surface are part of the product.
