# mini-shell

## Goal

Tiny interactive command runner: tokenize a line, spawn a child, wait, map errors.

## Layout

```
projects/mini-shell/
  Makefile
  src/main.c
  src/parse.c
  src/parse.h
  src/run.c
  src/run.h
  tests/test_parse.c
```

## Acceptance

- [ ] Split on whitespace; ignore empty tokens
- [ ] `cd` builtin (optional) or external commands via `execvp`-style API
- [ ] Non-zero child status becomes a typed error / exit code
- [ ] At least one unit test for the parser (no fork required)

## Non-goals

Pipes, redirects, job control.

## Depends

Modules 02, 04, 06, 13.
