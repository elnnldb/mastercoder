# JS Master — hardcore JS / TS / React programmer track

Become an **expert production programmer** in JavaScript, TypeScript, and React: language, SOLID/OOP, patterns, FP, XP, errors/logging, toolchain/WASM, **real production failures**, **security**, and **npm library delivery**.

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)

## How to use this

1. One module at a time (skip only if green **and** you can teach it).
2. `LESSON.md` → labs → `npm run lab -- XX-YY`.
3. Track in `progress/TRACK.md`. Re-do hard labs blind after 48h.
4. Capstones prove expert level.

```bash
cd jsmaster && npm install
npm run lab -- 00-01
npm test && npm run check
```

## Curriculum map

### A — Language & React

| # | Module | Outcome |
|---|--------|---------|
| 00 | [JS Core](./00-js-core/) | Closures, `this`, prototypes, coercion, iterators, Proxy |
| 01 | [Async & Event Loop](./01-async-event-loop/) | Microtasks, combinators, AbortController, async pool |
| 02 | [Types & FP](./02-types-fp/) | Advanced TS, Result, immutable updates |
| 03–08 | React deep → advanced → state → perf → test → a11y patterns | Expert React floor |

### B — Programmer discipline

| # | Module | Outcome |
|---|--------|---------|
| 09 | [OOP & SOLID](./09-oop-solid/) | SRP, OCP, LSP/ISP, DIP |
| 10 | [Design Patterns](./10-design-patterns/) | Factory, adapter, observer, command, middleware |
| 11 | [Functional Deep](./11-functional-deep/) | compose/pipe, transducers, pure domain |
| 12 | [XP & Engineering](./12-xp-engineering/) | TDD, refactor, YAGNI |
| 13 | [Errors & Logging](./13-errors-logging/) | AppError, structured logs, boundaries |
| 14 | [Compile & WASM](./14-compile-wasm/) | Emit mindset, WASM host, sourcemaps |

### C — Production hardcore

| # | Module | Outcome |
|---|--------|---------|
| 15 | [Production Issues](./15-production-issues/) | Stale async, partial failure, retry/backoff, prod perf |
| 16 | [Toolchain & Build](./16-toolchain-build/) | Targets, tree-shake graph, dual package / exports |
| 17 | [Security](./17-security/) | safe href, anti-pollution merge, supply-chain policy |
| 18 | [npm Delivery](./18-npm-delivery/) | Semver, package manifest, public API lock |

## Capstones

| Project | Proves |
|---------|--------|
| `mini-query` | Async cache architecture |
| `headless-select` | A11y compound UI |
| `perf-dashboard` | Measure → fix |
| `domain-kit` | SOLID + FP package |
| `observability-kit` | Errors + logger kit |
| `publish-kit` | Real packable npm library |

## Rules

- Why > trivia. Measure before memoizing.
- Effects = outside world only. Types encode invariants.
- Expected fail → Result; bugs → throw; logs structured + redacted.
- Security defaults on. YAGNI until second real use — then pattern.
- Libraries: semver + `exports` + peerDeps are part of the product.
