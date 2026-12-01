# MasterCoder — JS / TS / React track

Part of the [MasterCoder](../README.md) multi-language repo (`js/` folder).

Expert **production** programmer path for JavaScript, TypeScript, and React: language, SOLID/OOP, patterns, FP, XP, errors/logging, toolchain/WASM, production failures, security, npm delivery, and browser platform (Intl/IDB/hydration).

**Reference mode:** every lab is a **complete, commented sample** (tests green). Capstones in `projects/` remain briefs you build. See [WHY_TODOS.md](./WHY_TODOS.md).

- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (ECMA-262, WHATWG, RFCs)

```bash
cd jsmaster && npm install
npm run lab -- 00-01    # exact XX-YY id required
npm run check           # tsc (must stay green on stubs)
npm test                # all labs (red until you solve them)
npm run progress
```

## Curriculum

### A — Language & React
| # | Module | Outcome |
|---|--------|---------|
| 00–02 | JS / async / types | Runtime + Result + advanced TS |
| 03–08 | React deep → a11y patterns | Render model through compound UI |

### B — Programmer discipline
| # | Module | Outcome |
|---|--------|---------|
| 09–14 | SOLID → patterns → FP → XP → errors → WASM | Architecture + ship literacy |

### C — Production hardcore
| # | Module | Outcome |
|---|--------|---------|
| 15 | [Production Issues](./15-production-issues/) | Stale async, partial fail, retry, N+1, worker pool |
| 16 | [Toolchain & Build](./16-toolchain-build/) | Targets, tree-shake, dual package, Electron graphs |
| 17 | [Security](./17-security/) | safe href, anti-pollution, supply chain, CSP |
| 18 | [npm Delivery](./18-npm-delivery/) | Semver, manifest, public API |
| 19 | [Platform](./19-platform/) | Intl, durable kv, hydration safety |

## Capstones

See [projects/README.md](./projects/README.md) — briefs include acceptance checklists. Depends on modules beyond 00–08 for kit projects.

## Rules

- Why > trivia. Measure before memoizing.
- Effects = outside world. Types encode invariants.
- Expected fail → Result; bugs → throw; logs structured + redacted.
- Security defaults on. YAGNI until second use.
- Libraries: semver + `exports` + peerDeps are product.
