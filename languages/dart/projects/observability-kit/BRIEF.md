# observability-kit

**Proves:** Zones + structured error mapping + redacted logs

Scaffold when you reach this capstone:

```
projects/observability-kit/
  pubspec.yaml
  lib/
  test/
```

Ship:

1. `runTraced` zone helper with correlation id
2. Error → structured record (`code`, `message`, `cause`)
3. Redaction for secret keys (reuse 17-03 habits)

Prefer tests that fail first. Start from modules 04-03, 07, 17.
