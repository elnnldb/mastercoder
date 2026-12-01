# http-kit

**Proves:** Client boundary + timeout + retry budget

Scaffold when you reach this capstone:

```
projects/http-kit/
  pubspec.yaml
  lib/
  test/
```

Requirements:

1. Port `HttpClient` (abstract) — fake in tests
2. Timeout + retry with jitter/budget (15-03)
3. Map transport failures to typed domain errors at the boundary (07-04)
4. No secrets in error strings

Prefer tests that fail first. Start from modules 04, 07, 15, 17.
