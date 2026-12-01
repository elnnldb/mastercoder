# cli-kit

## Goal

Production-shaped CLI: clap args, config, typed errors, tracing.

## Layout

```
projects/cli-kit/
  Cargo.toml
  src/main.rs
  src/error.rs
  src/config.rs
  tests/cli.rs
```

## Acceptance

- [ ] `clap` subcommands with `--help`
- [ ] Config from file and/or env; clear precedence
- [ ] Typed errors mapped to exit codes
- [ ] `tracing` subscriber; request/run id field
- [ ] At least one integration test invoking the binary or library API

## Non-goals

TUI, plugin system.

## Depends

Modules 06, 12, 15.
