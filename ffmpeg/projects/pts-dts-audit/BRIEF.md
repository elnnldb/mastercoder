# pts-dts-audit

## Goal

Validate DTS monotonic + PTS≥DTS tables

## Layout

```
projects/pts-dts-audit/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected
- [ ] no dependency on ffmpeg binary for tests

## Depends

Module 07
