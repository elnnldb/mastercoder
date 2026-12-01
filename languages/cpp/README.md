# C++ Master — hardcore C++ programmer track

Become an **expert production programmer** in modern C++ (C++20): value semantics, RAII, OOP, templates, STL, smart pointers, exceptions, concurrency, moves, SOLID, patterns, ranges/FP, XP, **real production failures**, **security**, and **library delivery**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md) ← **read this**
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (ISO C++20, Core Guidelines)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind. Mark TRACK only when you can *teach* the lab.

1. One module at a time.
2. `LESSON.md` → read lab (impl + comments) → `make lab LAB=XX-YY` → re-type from memory.
3. Track in `progress/TRACK.md` (`make progress`). Re-do hard labs blind after 48h.
4. Capstones in [`projects/`](./projects/) prove expert level.

```bash
cd mastercoder/cpp
c++ --version          # Apple clang / g++ with C++20
make lab LAB=00-01     # or: ./scripts/run-lab.sh 00-01
make progress
make test              # all module labs

# Optional CMake path (if cmake installed):
cmake -S . -B build && cmake --build build && ctest --test-dir build --output-on-failure
```

## Curriculum map

### A — Language floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Value Semantics](./00-value-semantics/) | Copy, assign, value categories |
| 01 | [RAII & Ownership](./01-raii-ownership/) | ScopeGuard, owning buffers |
| 02 | [OOP & Virtual](./02-oop-virtual/) | Dispatch, slicing, interfaces |
| 03 | [Templates](./03-templates/) | Class/function templates, concepts |
| 04 | [STL](./04-stl/) | Containers, algorithms, iterators |
| 05 | [Smart Pointers](./05-smart-pointers/) | unique_ptr, shared/weak |

### B — Systems depth

| # | Module | Outcome |
|---|--------|---------|
| 06 | [Exceptions](./06-exceptions/) | Safety guarantees, Result style |
| 07 | [Concurrency](./07-concurrency/) | mutex, CV, atomics |
| 08 | [Move Semantics](./08-move-semantics/) | Rule of Five, perfect forwarding |

### C — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 09 | [Architecture & SOLID](./09-architecture-solid/) | Ports, OCP, ISP |
| 10 | [Design Patterns](./10-design-patterns/) | Builder, type erasure |
| 11 | [Ranges & FP](./11-ranges-fp/) | Pipelines, pure core |
| 12 | [XP & Testing](./12-xp-testing/) | TDD, refactor under tests |

### D — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 13 | [Production Issues](./13-production-issues/) | Partial failure, retry budget |
| 14 | [CMake & Toolchain](./14-cmake-toolchain/) | Features, warning hygiene |
| 15 | [Security](./15-security/) | Caps, overflow, secrets |
| 16 | [Library Delivery](./16-library-delivery/) | Public surface, semver/ABI |
| 17 | [stop_token Shutdown](./17-stop-token-shutdown/) | jthread cancel, CV wakeup |
| 18 | [Resilience](./18-resilience/) | Circuit breaker, token bucket |

## Capstones

| Project | Proves |
|---------|--------|
| `raii-pool` | RAII resource pool |
| `thread-safe-queue` | Concurrent DS |
| `cli-kit` | Production CLI shape |
| `domain-kit` | SOLID + FP package |
| `observability-kit` | Errors + structured context |
| `publish-lib` | Installable library surface |

## Rules

- Why > trivia. Types and RAII encode invariants.
- Effects at the edges. Pure core.
- Expected fail → `Result` / error codes at boundaries; bugs → `assert` / terminate; logs structured + redacted.
- Every owning resource has a destructor (or unique_ptr).
- YAGNI until second real use — then pattern.
- Libraries: semver + minimal public headers are part of the product.
