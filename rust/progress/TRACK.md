# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Ownership & Borrowing
- [ ] 00-01 Move semantics & partial moves
- [ ] 00-02 Shared vs mutable borrows
- [ ] 00-03 Copy vs Clone vs custom Clone
- [ ] 00-04 String/str and slice ownership

## 01 — Lifetimes & Advanced References
- [ ] 01-01 Lifetime elision rules
- [ ] 01-02 Structs holding references
- [ ] 01-03 Higher-ranked trait bounds
- [ ] 01-04 'static vs owned data

## 02 — Types, Generics & Traits
- [ ] 02-01 Generic functions & monomorphization
- [ ] 02-02 dyn Trait vs impl Trait
- [ ] 02-03 Associated types & defaults
- [ ] 02-04 Generic associated types sketch

## 03 — Smart Pointers & Interior Mutability
- [ ] 03-01 Box, Drop order, recursive types
- [ ] 03-02 Rc / Arc sharing
- [ ] 03-03 Cell, RefCell, borrow rules at runtime
- [ ] 03-04 OnceLock / LazyLock

## 04 — Enums & Pattern Matching
- [ ] 04-01 Match exhaustiveness & wildcards
- [ ] 04-02 @ bindings, guards, if-let chains
- [ ] 04-03 ! and Infallible-style APIs

## 05 — Collections & Iterators
- [ ] 05-01 Vec growth + HashMap entry API
- [ ] 05-02 map/filter/fold/flat_map pipelines
- [ ] 05-03 Implement Iterator + IntoIterator
- [ ] 05-04 FromIterator / collect tricks

## 06 — Error Handling
- [ ] 06-01 Typed error enum + Display + Error
- [ ] 06-02 Cause chain / source()
- [ ] 06-03 Map domain errors at API boundary

## 07 — Macros
- [ ] 07-01 macro_rules! DSL
- [ ] 07-02 TT muncher / repetition
- [ ] 07-03 Manual derive-equivalent codegen sketch

## 08 — Threads, Sync & Channels
- [ ] 08-01 Send/Sync mental model exercises
- [ ] 08-02 Mutex vs RwLock patterns
- [ ] 08-03 mpsc / crossbeam-style patterns
- [ ] 08-04 AtomicUsize + Ordering basics

## 09 — Async Rust
- [ ] 09-01 Hand-written Future
- [ ] 09-02 Pin & why self-referential needs it
- [ ] 09-03 select! / race cancellation
- [ ] 09-04 Concurrency-limited async pool

## 10 — Unsafe Rust & FFI
- [ ] 10-01 Safe wrapper over raw pointers
- [ ] 10-02 Document & uphold safety invariants
- [ ] 10-03 extern "C" round-trip sketch

## 11 — Architecture & SOLID in Rust
- [ ] 11-01 SRP + DIP with trait ports
- [ ] 11-02 OCP strategy registry
- [ ] 11-03 ISP — narrow traits over god traits

## 12 — Design Patterns
- [ ] 12-01 Newtype + type-state builder
- [ ] 12-02 Compile-time state machine
- [ ] 12-03 Tower-style middleware chain

## 13 — Functional Deep
- [ ] 13-01 Function composition helpers
- [ ] 13-02 and_then / map_or / transpose mastery
- [ ] 13-03 Pure core + impure edges

## 14 — XP, TDD & Property Testing
- [ ] 14-01 TDD fizzbuzz
- [ ] 14-02 Refactor legacy under tests
- [ ] 14-03 YAGNI written katas (5 scenarios)

## 15 — Production Issues
- [ ] 15-01 Propagate cancel without leaks
- [ ] 15-02 Batch with per-item outcomes
- [ ] 15-03 Retry + jitter + budget
- [ ] 15-04 Avoid alloc / clone on hot path

## 16 — Toolchain & Cargo
- [ ] 16-01 Feature flags & cfg gating
- [ ] 16-02 build.rs codegen sketch
- [ ] 16-03 Profile / LTO / strip decisions

## 17 — Security
- [ ] 17-01 Parse untrusted bytes safely
- [ ] 17-02 Cap sizes / timeouts
- [ ] 17-03 Zeroize / no log secrets

## 18 — Crate Delivery
- [ ] 18-01 Semver bump rules for Rust APIs
- [ ] 18-02 Minimize pub surface
- [ ] 18-03 Cargo.toml publish hygiene

## 19 — Observability Facades
- [ ] 19-01 Span façade (enter / attribute / end)
- [ ] 19-02 Counter registry
- [ ] 19-03 Histogram (count + sum + buckets)

## 20 — Graceful Shutdown
- [ ] 20-01 CancelToken (parent/child + wait)
- [ ] 20-02 Drain in-flight work after cancel

## 21 — Typed Config & Feature Flags
- [ ] 21-01 Typed config from key/value map
- [ ] 21-02 Feature flag store with overrides

## Capstones
- [ ] mini-runtime
- [ ] lockfree-queue
- [ ] cli-kit
- [ ] domain-kit
- [ ] observability-kit
- [ ] publish-crate
