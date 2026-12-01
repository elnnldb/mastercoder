# Hardcore programmer alignment

Not “learn the borrow checker.” **Become dangerous with Rust in production** — ownership, concurrency, unsafe soundness, architecture, failure modes, toolchain, security, and crate delivery.

## How the pieces fit

```
                     XP / TDD (14)
                          │
00–01 Ownership ──► 02 Traits ──► 11 SOLID ──► 12 Patterns
        │                │
        └──── 13 FP ─────┘
                │
      03–07 language depth (pointers, enums, iters, errors, macros)
                │
      08 threads ──► 09 async ──► 10 unsafe/FFI
                │
     06/15 errors ──► 15 production failures
                │
     16 cargo ◄──────┼──────► 17 security
                │
           18 crate publish
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Ownership | 00–01 | Predict moves/borrows without compiling |
| Type system | 02, 04, 12 | Invariants in types; typestate; GATs when needed |
| Memory | 03, 10 | Rc/Arc/Cell; sound `unsafe` wrappers |
| Errors | 06, 15 | Typed errors; source; boundaries |
| Concurrency | 08–09 | Send/Sync; cancel-safe async |
| SOLID / arch | 11 | Trait ports; no god modules |
| Patterns | 12 | Newtype, builder, typestate, middleware |
| FP | 05, 13 | Iterators; pure core |
| XP | 14 | Red-green-refactor; YAGNI |
| **Production** | **15** | Cancel, partial fail, retry, hot path |
| **Toolchain** | **16** | Features, build.rs, LTO |
| **Security** | **17** | Untrusted parse, DoS caps, secrets |
| **Delivery** | **18** | Semver, `pub` lock, manifest |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Batch archive | One item fails → whole job OK/fail wrongly | 15-02 settle |
| Long task | Dropped future leaves work running | 15-01 / 09-03 |
| Flaky vendor API | No backoff → ban | 15-03 |
| Hot parser | Alloc per byte → latency | 15-04 |
| FFI boundary | UB / unsound slice | 10 |
| Shared crate | Accidental breaking `pub` | 18 |

## Tooling

| Command | Purpose |
|---------|---------|
| `./scripts/run-lab.sh XX-YY` | Run one lab’s tests (`make lab` / `cargo lab`) |
| `./scripts/progress.sh` | TRACK summary + missing-file sanity |
| `cargo test --workspace` | All module labs |
| `cargo publish --dry-run` | Capstone delivery check |

Lab ids are exactly `XX-YY` (e.g. `00-01`). Written katas (e.g. 14-03) still have a `.rs` test file plus markdown under `labs/`.

## Capstones

See [`projects/README.md`](./projects/README.md):

`mini-runtime` · `lockfree-queue` · `cli-kit` · `domain-kit` · `observability-kit` · **`publish-crate`**
