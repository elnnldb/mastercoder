# 15 — Production Use Cases & Failure Modes

Tutorial code lies. Production code races, retries, partial-fails, and gets paged at 2am.

## Real systems you already touch

| System | Production realities |
|--------|----------------------|
| Electron archive puller | Partial site success, disk full, cookie expiry mid-batch, concurrency vs API rate limits |
| Large React tables | 10k+ rows, filter-on-type jank, stale closures after fast navigation |
| IPC bridges | Main crashes leave renderer hanging; version skew of preload API |
| Long jobs | Pause/resume, idempotent retries, progress that lies if you count wrong |

## Classic production bugs (JS/TS/React)

1. **Stale async** — response for request N-1 applied after N (fix with AbortController + ignore flag)
2. **Double-submit / double-fetch** — no in-flight dedupe
3. **Partial failure swallowed** — `Promise.all` vs `allSettled`; one PDF fails, whole job “succeeds”
4. **Timezone / DST** — `new Date('2024-01-05')` parse traps; store UTC, format for display
5. **Memory leaks** — subscriptions, growing caches, detached DOM in SPAs, Electron `BrowserWindow` not destroyed
6. **Silent catch** — `catch (e) { console.log(e) }` then continue corrupted state
7. **Config drift** — env missing in prod only; feature flags default wrong
8. **Race on shared files** — two archive jobs writing same path

## Production performance (beyond module 06)

- **N+1 in the UI** — fetch per row instead of batch
- **JSON.parse of multi‑MB reports on main thread** → worker or streaming
- **Unbounded concurrency** → async pool (01-04)
- **Render thrash** — context value new object every parent render
- **Bundle bloat** — accidental `import _ from 'lodash'` full lib
- **Electron**: do heavy FS/CPU in main or utility process, not renderer

## Observability in prod

Every long job needs: `jobId`, `phase`, `counts`, `durationMs`, `error.code`, outcome. If you cannot answer “which site failed and why” from logs, you are not production-ready.

## Lab ethos

Implement: stale-guard, partial-fail batch, retry/backoff, batch-vs-N+1, worker-pool (15-05), **HTTP cache/revalidate** (15-06), **streaming line parse** (15-07) for multi‑MB logs/reports.


## Diagram

```text
Symptom → measure → hypothesize → fix → verify
  ┌─────────┐   ┌──────┐   ┌───────┐
  │ latency │   │ CPU  │   │ leaks │
  │ errors  │──▶│ heap │──▶│ races │
  └─────────┘   └──────┘   └───────┘
  Reproduce locally · add guardrails · ship
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
