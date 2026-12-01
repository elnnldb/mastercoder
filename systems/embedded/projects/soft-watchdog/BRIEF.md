# soft-watchdog

## Goal

Software window watchdog that expects periodic task heartbeats; trip on early/late feed.

## Layout

```
projects/soft-watchdog/
  Makefile
  src/main.c
  src/swdt.c
  src/swdt.h
  tests/test_swdt.c
```

## Acceptance

- [ ] Configurable `[min,max]` feed window
- [ ] Multiple channels (task IDs) must all feed
- [ ] Trip callback records reason (early/late/missing)
- [ ] Host tests cover early, late, healthy paths

## Non-goals

Hardware IWDG register programming.

## Depends

Modules 04, 08, 09.
