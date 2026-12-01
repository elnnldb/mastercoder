# Hardcore programmer alignment

Not “learn syntax.” **Become dangerous with C++ in production** — value semantics, RAII, concurrency, exception safety, architecture, failure modes, toolchain, security, and library delivery.

## How the pieces fit

```
                     XP / TDD (12)
                          │
00 Values ──► 01 RAII ──► 09 SOLID ──► 10 Patterns
        │         │
        └──── 11 FP / ranges ─────┘
                │
      02–05 language depth (OOP, templates, STL, smart ptrs)
                │
      06 exceptions ──► 07 threads ──► 08 moves
                │
     13 production failures
                │
     14 cmake ◄──────┼──────► 15 security
                │
           16 library delivery
                │
     17 stop_token shutdown ──► 18 resilience
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Values / categories | 00, 08 | Predict copy/move without compiling |
| Ownership | 01, 05, 08 | RAII everywhere; no naked owning raw ptrs |
| Type system | 02, 03, 10 | Virtual ports; templates; type erasure |
| STL | 04, 11 | Algorithms + ranges over raw loops |
| Errors | 06, 13 | Safety guarantees; Result at boundaries |
| Concurrency | 07, 17 | mutex RAII; CV predicate; jthread/stop_token |
| SOLID / arch | 09 | Abstract ports; no god classes |
| Patterns | 10 | Builder, erasure — when earned |
| FP | 11 | Pure core; impure edges |
| XP | 12 | Red-green-refactor; characterization tests |
| **Production** | **13** | Partial fail, retry budget |
| **Toolchain** | **14** | C++20 features, warnings, sanitizers |
| **Security** | **15** | Caps, overflow, secret scrub |
| **Delivery** | **16** | Minimal `pub` surface, semver/ABI |
| **Shutdown** | **17** | jthread cancel; CV wakeup on stop |
| **Resilience** | **18** | Circuit breaker; token bucket |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Batch archive | One item fails → whole job OK/fail wrongly | 13-01 settle |
| Flaky vendor API | No backoff → ban / thundering herd | 13-02 |
| Config reload | Throw mid-update → corrupt state | 06-01 strong |
| Wire parser | Length claim → OOM | 15-01 |
| Shared library | Accidental ABI break | 16-02 |
| Hot path | Alloc / lock per byte → latency | 04 / 07 / 08 |
| Worker cancel | Stop ignored while blocked on CV | 17 |
| Sick dependency | Retry storm / unbounded QPS | 18 |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab LAB=XX-YY` | Build + run one lab |
| `./scripts/run-lab.sh XX-YY` | Same |
| `make progress` | TRACK summary + missing-file sanity |
| `make test` | All module labs |
| `cmake -S . -B build && cmake --build build && ctest --test-dir build` | CMake path |

Lab ids are exactly `XX-YY` (e.g. `00-01`).

## Capstones

See [`projects/README.md`](./projects/README.md):

`raii-pool` · `thread-safe-queue` · `cli-kit` · `domain-kit` · `observability-kit` · **`publish-lib`**
