# hardfault-reporter

## Goal

Capture a fault frame and emit a compact UART report (PC/LR/PSR/SP) for host tests.

## Layout

```
projects/hardfault-reporter/
  Makefile
  src/main.c
  src/fault.c
  src/fault.h
  src/report.c
  src/report.h
  tests/test_report.c
```

## Acceptance

- [ ] `fault_capture` copies a fixed frame (no malloc)
- [ ] Reporter formats a single golden line/frame on UART TX
- [ ] Second fault does not overflow — sticky first or last policy documented
- [ ] Host test matches golden bytes

## Non-goals

Full CoreDebug/DEMCR integration, semihosting.

## Depends

Modules 05, 10, 13.
