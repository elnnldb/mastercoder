# nal-framing-kit

## Goal

Annex-B ↔ length-prefix convert with goldens

## Layout

```
projects/nal-framing-kit/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected
- [ ] no dependency on ffmpeg binary for tests

## Depends

Module 02
