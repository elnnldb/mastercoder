# 13 — Errors, Exceptions & Logging

Expert code fails **loudly, locally, and observably**.

## Error strategy (layers)

```
UI / IPC boundary     → map to user messages + error codes; never leak stacks to users
Application service   → Result or typed errors for expected failures
Domain                → prefer Result / validation; throw only for programmer bugs
Infrastructure        → wrap vendor errors; attach cause
```

## Throw vs Result

| Use | When |
|-----|------|
| `throw` | Invariant broken, truly unexpected, cannot continue |
| `Result` / `{ ok:false }` | Expected: not found, validation, cancelled, permission |
| `AbortError` | Cancellation — often not a “failure” to log as error |

## Custom errors

```ts
class AppError extends Error {
  constructor(
    message: string,
    readonly code: string,
    readonly cause?: unknown
  ) {
    super(message)
    this.name = 'AppError'
  }
}
```

Preserve `cause` (ES2022) for chains. Use `Error.isError` / duck-typing at boundaries.

## Logging

Levels: `debug` < `info` < `warn` < `error` < `fatal`

**Structured logs** (JSON fields): `level`, `msg`, `requestId`, `scanId`, `durationMs`, `err.code`

Never log secrets (tokens, cookies, passwords). Redact.

In Electron: main-process logger → file; renderer → IPC to main or a sink. Correlate with `requestId`.

## React

- Error boundaries for render crashes
- Async errors in effects → local state + logger, not only `console.log`
- Do not swallow: `catch (e) {}`


## Diagram

```text
Error → classify → handle or propagate
  ┌────────┐   ┌──────────┐   ┌───────┐
  │ domain │ → │ log+ctx  │ → │ sink  │
  └────────┘   └──────────┘   └───────┘
  structured fields · correlation id · levels
```

## Checkpoint

1. Is “scan not found” an exception or a Result?
2. What fields belong on every archive-job log line?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
