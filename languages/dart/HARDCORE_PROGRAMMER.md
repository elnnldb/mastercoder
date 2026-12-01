# Hardcore programmer alignment

Not “learn null safety.” **Become dangerous with Dart in production** — types, async/streams/isolates, FFI soundness, architecture, failure modes, toolchain, security, and package delivery.

## Learn-The-Hard-Way (how this track trains)

Labs are **filled references**, not empty stub piles. Protocol:

```
READ LESSON → RUN tests (green) → STUDY code → WIPE bodies → REIMPLEMENT blind → TEACH → 48h HARD MODE
```

Expert bar: green twice (reference + your rebuild), checkpoint questions without scrolling, capstones from *your* code.

## How the pieces fit

```
                     XP / TDD (14)
                          │
00 Null safety ──► 01–02 OOP/Generics ──► 11 SOLID ──► 12 Patterns
        │                │
        └──── 13 FP ─────┘
                │
      03–09 language depth (collections, async, streams, isolates, errors, FFI, codegen)
                │
      04 futures ──► 05 streams ──► 06 isolates
                │
     07/15 errors ──► 15 production failures
                │
     16 pub ◄──────┼──────► 17 security
                │
           18 package publish
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Null / types | 00 | Predict promotion without the analyzer |
| OOP / generics | 01–02 | Sealed exhaustiveness; variance awareness |
| Collections | 03 | Custom Iterable; lazy pipelines |
| Async | 04–05 | Zones; backpressure; cancel |
| Concurrency | 06 | Isolate.run + ports; sendable discipline |
| Errors | 07, 15 | Result; cause chains; boundaries |
| FFI | 08 | Safe wrappers; single free |
| SOLID / arch | 11 | Ports; no god libraries |
| Patterns | 12 | Adapter, middleware chain |
| FP | 13 | Pure core; Option/Result |
| XP | 14 | Red-green-refactor; YAGNI |
| **Production** | **15** | Cancel, partial fail, retry, offload |
| **Toolchain** | **16** | pubspec, AOT/JIT, lints |
| **Security** | **17** | Untrusted parse, DoS caps, secrets |
| **Delivery** | **18** | Semver, export lock, pub hygiene |

## Production use cases

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Batch job | One item fails → whole job OK/fail wrongly | 15-02 settle |
| Long task | Dropped future leaves work running | 15-01 / 04-04 |
| Flaky vendor API | No backoff → ban | 15-03 |
| Hot CPU loop | Blocks event loop → jank | 15-04 / 06 |
| FFI boundary | Double-free / dangling pointer | 08 |
| Shared package | Accidental breaking export | 18 |

## Capstones

`mini-cli` · `isolate-pool` · `domain-kit` · `observability-kit` · `http-kit` · **`publish-package`**
