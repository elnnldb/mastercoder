# domain-kit

Reusable domain package proving SOLID + FP:

```
projects/domain-kit/
  src/
    result.ts          # Result helpers (from 02/11)
    errors.ts          # AppError family (from 13)
    scans/
      types.ts         # branded ScanId, Finding
      parse.ts         # pure normalize
      score.ts         # SeverityStrategy registry (09)
    ports.ts           # ReportFetcher etc.
  src/*.test.ts
```

Rules: no React import; no `console.log`; all expected failures as Result; throw only on invariants.
