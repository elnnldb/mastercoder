# observability-kit

Extract production-ready:

- `createLogger` + redact + child bindings (13-02)
- `AppError` / `toApiResult` (13-01, 13-03)
- optional `withRequestId` middleware (10-03)

Ship with tests. Then wire a thin adapter into one of your Electron apps (log archive jobs with `requestId` + `scanId`).
