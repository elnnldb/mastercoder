# fourcc-tool

## Goal

CLI FourCC pack/unpack + codec table

## Layout

```
projects/fourcc-tool/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected
- [ ] no dependency on ffmpeg binary for tests

## Depends

Module 01
