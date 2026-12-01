# C Master — hardcore C programmer track

Become an **expert production programmer** in C: types, pointers, memory, linkage,
dynamic allocation, I/O, the preprocessor, pthreads, undefined behavior, SOLID-via-
opaque-types, patterns, XP, **errors/logging**, **production failures**, **CMake**,
**security**, and **library delivery**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (ISO C11/C17, POSIX, CERT C)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind. Mark TRACK only when you can *teach* the lab.

1. One module at a time.
2. `LESSON.md` → read lab (impl + why-comments) → `make lab ID=XX-YY` → re-type from memory.
3. Track in `progress/TRACK.md`. Re-do hard labs blind after 48h.
4. Capstones in [`projects/`](./projects/) prove expert level.

```bash
cd mastercoder/c
cc --version          # clang or gcc; C11
make lab ID=00-01     # one lab
make test             # all labs
```

## Curriculum map

### A — Language floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Basics](./00-basics/) | Types, ops, control flow, sizeof |
| 01 | [Pointers & Memory](./01-pointers-memory/) | Addresses, deref, arithmetic, aliasing |
| 02 | [Arrays & Strings](./02-arrays-strings/) | Arrays decay, C strings, buffers |
| 03 | [Structs & Unions](./03-structs-unions/) | Layout, padding, tagged unions |
| 04 | [Functions & Linkage](./04-functions-linkage/) | static/extern, inline, fn pointers |
| 05 | [Dynamic Allocation](./05-dynamic-alloc/) | malloc/free, realloc, ownership |
| 06 | [File I/O](./06-file-io/) | stdio text/binary, error checking |
| 07 | [Preprocessor](./07-preprocessor/) | Hygiene, X-macros, include guards |

### B — Systems & correctness

| # | Module | Outcome |
|---|--------|---------|
| 08 | [Pthreads](./08-pthreads/) | Mutex, condvar, producer/consumer |
| 09 | [Undefined Behavior](./09-undefined-behavior/) | Safe patterns around UB landmines |

### C — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 10 | [Architecture & SOLID](./10-architecture-solid/) | Opaque ports, DIP, OCP strategies |
| 11 | [Design Patterns](./11-design-patterns/) | Opaque handle, vtable strategy |
| 12 | [XP & Testing](./12-xp-testing/) | TDD, table-driven tests |
| 13 | [Errors & Logging](./13-errors-logging/) | Error codes, structured logs |

### D — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 14 | [Production Issues](./14-production-issues/) | Partial failure, retry/backoff |
| 15 | [Build & CMake](./15-build-cmake/) | Feature macros, CMake layout |
| 16 | [Security](./16-security/) | Bounds, safe parse of untrusted input |
| 17 | [Library Delivery](./17-library-delivery/) | API version, header hygiene |
| 18 | [Signals & Shutdown](./18-signals-shutdown/) | Self-pipe SIGTERM/INT, pool drain |
| 19 | [Sockets & Backpressure](./19-sockets-backpressure/) | Echo timeout, bounded work queue |

## Capstones

See [`projects/`](./projects/): `mini-shell` · `arena-allocator` · `thread-pool` · `logging-lib` · `safe-parser` · `publish-lib`

## Rules

- Why > trivia. Ownership is a comment + convention until you encode it in types.
- Effects at the edges. Pure core when possible.
- Expected fail → error codes / Result-like structs; bugs → `assert` / abort.
- Every `malloc` has a free path; every lock has an unlock path.
- YAGNI until second real use — then pattern.
- Libraries: stable headers + ABI discipline are part of the product.
