# mqtt-packet-tool

## Goal

Encode/decode MQTT fixed header + remaining length

## Layout

```
projects/mqtt-packet-tool/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] round-trip or parse goldens pass
- [ ] truncated / mutated input rejected

## Depends

Module 04
