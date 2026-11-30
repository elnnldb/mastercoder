# Hardcore programmer alignment

Not “learn React hooks.” **Become dangerous with JavaScript, TypeScript, and React in production** — language, paradigms, architecture, failure modes, toolchain, security, and library delivery.

## How the pieces fit

```
                         XP / TDD (12)
                              │
00–01 JS ──► 02 Types ──► 09 SOLID ──► 10 Patterns
                │              │
                └──── 11 FP ───┘
                        │
              React 03–08 (consumes all)
                        │
         13 errors/logs ──► 15 production failures
                        │
         14 WASM ◄───────┼──────► 16 toolchain (tsc/bundle/dual package)
                        │
                   17 security
                        │
                   18 npm publish
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Language | 00–01 | Predict runtime without running |
| TypeScript | 02, 09, 13 | Invariants in types; branded IDs |
| SOLID / OOP | 09 | Ports/adapters; no god pages |
| Patterns | 10 | Name smell → apply pattern |
| FP | 02, 11 | Pure core; impure edges |
| XP | 07, 12 | Red-green-refactor; YAGNI |
| React | 03–08 | Concurrent UI, a11y, architecture |
| Errors / logs | 13 | AppError; structured; redact |
| WASM | 14 | Host contract + when *not* to use |
| **Production issues** | **15** | Stale async, partial fail, retry, N+1 |
| **Toolchain** | **16** | Targets, tree-shake, `exports`, dual hazard |
| **Security** | **17** | XSS href, anti-pollution, supply chain |
| **npm delivery** | **18** | Semver, manifest, public API lock |
| Perf | 06, 15 | Measure; virtualize; batch; main-thread hygiene |

## Production use cases (your world)

| Use case | Failure mode | Module skill |
|----------|--------------|--------------|
| Archive many scans | One PDF fails → whole job “OK” | 15-02 allSettled summary |
| Fast site switching | Stale fetch paints wrong site | 15-01 requestId guard |
| Flaky vendor API | No backoff → ban / thundering herd | 15-03 retry + jitter |
| Huge HTML reports | Main-thread parse jank | 06 + 15-04; workers later |
| Electron IPC | Stack traces leak; secrets in logs | 13 boundary + redact |
| Ship shared util | Wrong `exports` → dual React copies | 16–18 |

## Compilation — not only WASM

| Layer | What | Module |
|-------|------|--------|
| Typecheck | `tsc` strict | 02, 14 |
| Transform | JSX, downlevel, SWC/Babel/esbuild | 16 |
| Bundle | Vite/Rollup/webpack; code-split | 16 |
| Tree-shake | sideEffects, named ESM | 16 |
| Dual package | `import`/`require` exports | 16, 18 |
| Native speed | WASM | 14 |
| Ship library | `npm pack` / publish | 18 |

## Security (defensive)

- Safe URLs / no `javascript:` hrefs  
- Safe merges (block `__proto__`)  
- Lockfiles + install-script policy  
- Secrets never in renderer bundles  

## npm library delivery

- Semver is a contract (types included)  
- `exports` + `files` + `peerDependencies`  
- Do not export `_internals`  
- `npm pack --dry-run` before publish  

## Capstones

`mini-query` · `headless-select` · `perf-dashboard` · `domain-kit` · `observability-kit` · **`publish-kit`**
