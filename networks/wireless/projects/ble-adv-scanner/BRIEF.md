# ble-adv-scanner

## Goal

Parse ADV payloads into a structured table (flags, name, UUIDs).

## Layout

```
projects/ble-adv-scanner/
  Makefile
  src/
  tests/
```

## Acceptance

- [ ] AD walk is bounds-safe
- [ ] golden PDU fixtures
- [ ] unknown AD types skipped

## Depends

Modules 03, 11.
