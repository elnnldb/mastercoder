# adts-frame-scan

## Goal

Scan ADTS frames; reject bad lengths

## Layout

```
projects/adts-frame-scan/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected
- [ ] no dependency on ffmpeg binary for tests

## Depends

Module 06
