# Hardcore programmer alignment

Not “learn Python syntax.” **Become dangerous with Python in production** — data model, typing, concurrency, architecture, failure modes, toolchain, security, and library delivery.

## Learn-The-Hard-Way

```
READ LESSON → RUN tests (green) → STUDY code → WIPE bodies → REIMPLEMENT blind → TEACH → 48h HARD MODE
```

## How the pieces fit

```
00 data model ──► 01 OOP/protocols ──► 02 typing ──► 08 SOLID ──► 09 patterns
        │                                    │
        └──── 10 FP ─────────────────────────┘
                │
      03–07 iterators / async / threads / descriptors / errors
                │
     12 production ◄── 07 errors
                │
     13 packaging ◄────┼──────► 14 security
                │
           15 library delivery
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Data model | 00 | eq/hash contracts without docs |
| OOP / protocols | 01 | ABC vs Protocol deliberate |
| Typing | 02 | Generics + overloads that help |
| Iterators | 03 | Reusable iterable vs one-shot |
| Async | 04 | Cancel + settle |
| Threads/process | 05 | Lock discipline; picklability |
| Descriptors/meta | 06 | Registry without god switches |
| Errors/logging | 07 | Cause chains; structured fields |
| SOLID / patterns | 08–09 | Ports; middleware |
| FP / XP | 10–11 | Result; fakes over mocks |
| **Production** | **12** | Retry; partial settle |
| **Toolchain** | **13** | Semver; entry points |
| **Security** | **14** | Caps; redaction |
| **Delivery** | **15** | API surface; deprecations |

## Capstones

See `projects/` — `mini-cli` · `async-worker` · `domain-kit` · `observability-kit` · `publish-package`
