# conformance-gate

## Goal

Checklist + parse-error metrics release gate

## Layout

```
projects/conformance-gate/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected

## Depends

Module 15
