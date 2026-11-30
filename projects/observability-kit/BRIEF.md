# observability-kit

## Goal

Production logging + error boundary DTOs reusable across Electron apps.

## Acceptance

- [ ] `createLogger` + redact + `child` bindings
- [ ] `AppError` / `NotFoundError` / `ValidationError` + cause chain
- [ ] `toApiResult` / `toApiResultAsync` (hide INTERNAL messages)
- [ ] Optional `withRequestId` middleware
- [ ] Tests for redaction + mapping
- [ ] README: how to wire into an Electron main logger

## Stretch

Log one archive-job line from BurpSuite Helper with `requestId` + `scanId`.

## Depends

13, 10.
