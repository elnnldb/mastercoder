# ota-slot-manager

## Goal

A/B firmware slot metadata with CRC verification and boot selection.

## Layout

```
projects/ota-slot-manager/
  Makefile
  src/main.c
  src/slots.c
  src/slots.h
  tests/test_slots.c
```

## Acceptance

- [ ] Two slots with version + CRC + valid flag
- [ ] `select_boot_slot` prefers highest valid version
- [ ] Corruption fails verify and falls back
- [ ] Mark slot pending → confirm after successful boot sketch

## Non-goals

Flash drivers, ciphertext, real crypto signatures.

## Depends

Modules 11, 15, 16.
