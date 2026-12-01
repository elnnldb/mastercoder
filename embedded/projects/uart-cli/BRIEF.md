# uart-cli

## Goal

Line-buffered CLI over simulated UART: parse commands, respond with golden frames.

## Layout

```
projects/uart-cli/
  Makefile
  src/main.c
  src/cli.c
  src/cli.h
  tests/test_cli.c
```

## Acceptance

- [ ] Commands: `help`, `echo <text>`, `uptime`
- [ ] RX ring → line assemble on `\n`
- [ ] Overrun increments a counter visible via `stats`
- [ ] At least one golden request/response test

## Non-goals

Full shell, autocompletion.

## Depends

Modules 05, 13.
