# Kotlin Master — hardcore Kotlin programmer track

Become an **expert production programmer** in Kotlin: null safety, OOP+FP, coroutines,
collections, variance, DSL/inline, multiplatform sketch, errors, SOLID, patterns, XP,
**production failures**, **Gradle toolchain**, **security**, and **library delivery**.

**Learn-The-Hard-Way:** filled references → green → wipe → blind rebuild.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (Kotlin language spec, KEEP)

## Requirements

- JDK 17+ and `kotlinc` / `kotlin` on PATH (Homebrew: `brew install kotlin`).
- Coroutines labs need `kotlinx-coroutines-core` on the compile classpath.
  The Makefile downloads it into `lib/` on first run (or set `COROUTINES_JAR`).
- No Gradle required for labs (Makefile). Use Gradle for real KMP/publishing (module 12).

```bash
cd kotlin
kotlinc -version
./scripts/run-lab.sh 00-01
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Null Safety](./00-null-safety/) | T?, elvis, lateinit |
| 01 | [OOP + FP](./01-oop-fp/) | sealed, extensions |
| 02 | [Coroutines](./02-coroutines/) | structured, timeout |
| 03 | [Collections](./03-collections/) | groupBy, Sequence |
| 04 | [Generics & Variance](./04-generics-variance/) | in/out |
| 05 | [DSL & Inline](./05-dsl-inline/) | reified, builders |
| 06 | [Multiplatform Sketch](./06-multiplatform-sketch/) | Clock port, shared domain |
| 07 | [Errors](./07-errors/) | Result, causes |
| 08 | [Architecture & SOLID](./08-architecture-solid/) | ports, strategy |
| 09 | [Design Patterns](./09-design-patterns/) | factory, observer |
| 10 | [XP & Testing](./10-xp-testing/) | TDD, fakes |
| 11 | [Production Issues](./11-production-issues/) | retry, settle |
| 12 | [Gradle Toolchain](./12-gradle-toolchain/) | classpath, semver |
| 13 | [Security](./13-security/) | path jail, redact |
| 14 | [Library Delivery](./14-library-delivery/) | API surface, compat |
| 15 | [Flow Backpressure](./15-flow-backpressure/) | channel capacity, cancel |
| 16 | [Resilience](./16-resilience/) | circuit breaker, timeout |

## Capstones

See [projects/](./projects/).
