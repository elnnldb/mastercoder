# cli-kit

## Goal

Production-shaped CLI: subcommands, config precedence, typed errors → exit codes.

## Layout

```
projects/cli-kit/
  CMakeLists.txt
  src/main.cpp
  src/error.hpp
  src/config.hpp
  tests/cli_test.cpp
```

## Acceptance

- [ ] `--help` and at least two subcommands
- [ ] Config from file and/or env; clear precedence
- [ ] Typed errors mapped to exit codes
- [ ] At least one integration-style test of the library API

## Non-goals

TUI, plugin system.

## Depends

Modules 06, 10, 13.
