# isolate-pool

**Proves:** Bounded CPU offload with `Isolate.run` / port workers

Scaffold when you reach this capstone:

```
projects/isolate-pool/
  pubspec.yaml
  lib/isolate_pool.dart
  test/
```

Requirements:

1. `map` / `run` with max concurrency N
2. Preserve result order
3. Propagate worker errors without killing the pool
4. Document sendable payload rules

Prefer tests that fail first. Start from modules 06 and 15-04.
