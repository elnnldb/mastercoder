# Java Master — hardcore JVM programmer track

Become an **expert production programmer** in Java: JVM basics, OOP, generics, collections,
streams, concurrency, memory/GC, exceptions, NIO, SOLID, patterns, XP, **production failures**,
**build tooling**, **security**, and **library delivery**.

**Learn-The-Hard-Way:** labs ship as **filled, annotated references**. Study → run green → wipe → rebuild blind.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (JLS, JVMS, JSRs/JEPs)

## Requirements

- JDK 17+ (`javac` / `java` on PATH). Verified against JDK 21.
- No Maven/Gradle required for labs (Makefile + tiny assert harness).
- Optional: install Maven/Gradle later for module 13 / real libraries.

```bash
cd java
javac -version
./scripts/run-lab.sh 00-01
# or: make lab LAB=00-01
```

## Curriculum map

### A — Language & JVM floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [JVM Basics](./00-jvm-basics/) | equals/hashCode, boxing traps |
| 01 | [OOP Deep](./01-oop-deep/) | sealed, records, composition |
| 02 | [Generics](./02-generics/) | PECS, bounds |
| 03 | [Collections](./03-collections/) | maps, safe iteration |
| 04 | [Streams & FP](./04-streams-fp/) | pipelines, Optional |
| 05 | [Concurrency](./05-concurrency/) | atomics, bounded pools |
| 06 | [Memory & GC](./06-memory-gc/) | weak cache, churn |
| 07 | [Exceptions](./07-exceptions/) | TWR suppressed, causes |
| 08 | [IO & NIO](./08-io-nio/) | UTF-8 paths, streaming |

### B — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 09 | [Architecture & SOLID](./09-architecture-solid/) | ports, strategy |
| 10 | [Design Patterns](./10-design-patterns/) | factory, observer |
| 11 | [XP & Testing](./11-xp-testing/) | TDD, fakes |

### C — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 12 | [Production Issues](./12-production-issues/) | retry, settle |
| 13 | [Build Maven/Gradle](./13-build-maven-gradle/) | classpath, semver |
| 14 | [Security](./14-security/) | path jail, redact |
| 15 | [Library Delivery](./15-library-delivery/) | API surface, compat |
| 16 | [Resilience](./16-resilience-bulkhead/) | breaker, bulkhead, timeout |
| 17 | [Transactions & Migrations](./17-transactions-migrations/) | tx boundaries, migrations |

## Capstones

See [projects/](./projects/).

## Rules

- Why > trivia. Types and contracts encode invariants.
- Effects at the edges. Pure core when possible.
- Bound pools, timeouts, and retries.
- YAGNI until second real use.
- Hardcore bar: green twice (study + blind rebuild), then teach.
