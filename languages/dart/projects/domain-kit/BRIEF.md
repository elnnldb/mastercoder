# domain-kit

**Proves:** Typed domain + ports/adapters, no I/O in core

Scaffold when you reach this capstone:

```
projects/domain-kit/
  pubspec.yaml
  lib/
  test/
```

Add this package standalone (or path-dep from a demo). Prefer tests that fail first.

- Pure core: entities + use-cases
- Ports: abstract repositories / clocks
- Adapters only at the edge
- Optional: Option/Result from module 13

Start from the related modules in `HARDCORE_PROGRAMMER.md` (11, 13, 07).
