# domain-kit

## Goal

Reusable domain package (no React) proving SOLID + FP + Result errors.

## Layout

```
projects/domain-kit/
  src/result.ts
  src/errors.ts
  src/scans/types.ts      # branded ScanId, Finding
  src/scans/parse.ts      # pure normalize
  src/scans/score.ts      # SeverityStrategy registry
  src/ports.ts            # ReportFetcher
  src/*.test.ts
  package.json            # optional publishable
  README.md
```

## Acceptance

- [ ] No `react` import
- [ ] No `console.log`
- [ ] Expected failures as `Result`
- [ ] Throw only on invariants (`AppError`)
- [ ] Strategy registry for severity (OCP)
- [ ] Tests cover parse + score + ports with fake fetcher

## Depends

02, 09–11, 13.
