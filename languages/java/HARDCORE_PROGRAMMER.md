# Hardcore programmer alignment

Not “learn Java syntax.” **Become dangerous with Java in production** — JVM contracts, concurrency,
architecture, failure modes, build hygiene, security, and library delivery.

## Learn-The-Hard-Way

```
READ LESSON → RUN lab (green) → STUDY code → WIPE bodies → REIMPLEMENT blind → TEACH → 48h HARD MODE
```

## How the pieces fit

```
                     XP / TDD (11)
                          │
00 JVM ──► 01–02 OOP/Generics ──► 09 SOLID ──► 10 Patterns
        │
      03–08 language depth (collections, streams, concurrency, GC, exceptions, NIO)
                │
     07/12 errors ──► 12 production failures
                │
     13 build ◄──────┼──────► 14 security
                │
           15 library delivery
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| JVM / equals | 00 | Predict boxing/`==` traps |
| OOP / generics | 01–02 | Sealed exhaustiveness; PECS |
| Collections / streams | 03–04 | Safe iteration; Optional boundaries |
| Concurrency / GC | 05–06 | Bounded pools; weak caches |
| Errors / IO | 07–08 | Suppressed; UTF-8 discipline |
| SOLID / patterns / XP | 09–11 | Ports; fakes; YAGNI |
| **Production** | **12** | Retry budget; settle |
| **Build** | **13** | Classpath; semver |
| **Security** | **14** | Path jail; redact |
| **Delivery** | **15** | Minimal API; compat |

## Capstones

`mini-cli` · `thread-pool-kit` · `domain-kit` · `retry-kit` · `secure-io-kit` · `publish-lib`
