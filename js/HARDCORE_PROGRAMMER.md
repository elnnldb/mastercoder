# Hardcore programmer alignment

**Become dangerous with JavaScript, TypeScript, and React in production** — language, paradigms, architecture, failure modes, toolchain, security, library delivery, and browser platform.

## Map

```
00–01 JS ──► 02 Types ──► 09 SOLID ──► 10 Patterns
                │              │
                └──── 11 FP ───┘          XP (12)
                        │
              React 03–08 (+ 04-04 Suspense/portal)
                        │
         13 errors/logs ──► 15 production (+ workers)
                        │
         14 WASM ◄───────┼──────► 16 toolchain (+ Electron graphs)
                        │
                   17 security (+ CSP)
                        │
                   18 npm publish
                        │
                   19 platform (Intl / IDB / hydration)
```

| Concern | Modules |
|---------|---------|
| Language / async | 00–01, 01-05 |
| TypeScript | 02, 09, 13 |
| SOLID / patterns / FP / XP | 09–12 |
| React | 03–08, 04-04 |
| Errors / logs | 13 |
| Production failures / perf | 06, 15 |
| WASM / toolchain / Electron | 14, 16 |
| Security / CSP | 17 |
| npm libraries | 18 |
| Intl / durable storage / SSR awareness | 19 |

## Production ↔ labs

| Use case | Lab skill |
|----------|-----------|
| Fast navigation stale fetch | 15-01, 03-02 |
| One PDF fails archive batch | 15-02, 01-05 |
| Flaky vendor API | 15-03 |
| Huge report parse | 15-05 offload heuristic + workers pattern |
| Electron privilege split | 16-04 |
| XSS href / CSP | 17-01, 17-04 |
| Ship shared util | 18 + publish-kit |

## Tooling notes

- `npm run check` = **tsc only** (stubs must typecheck; unfair contracts fixed)
- `npm test` = all labs (expected red until solved)
- `npm run lab -- XX-YY` requires exact id (`00-01`, not `1`)
- Capstone briefs list module dependencies and acceptance checklists
