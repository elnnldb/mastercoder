# mini-cli

**Proves:** Args parsing + typed errors + process exit codes

Scaffold when you reach this capstone:

```
projects/mini-cli/
  pubspec.yaml
  bin/mini_cli.dart
  lib/
  test/
```

Build a tiny CLI that:

1. Parses `greet <name>` and `version`
2. Maps domain errors to exit codes (0 / 1 / 64)
3. Never prints stack traces for expected user errors

Prefer tests that fail first (`dart test`). Start from modules 07, 11, 15, 18.
