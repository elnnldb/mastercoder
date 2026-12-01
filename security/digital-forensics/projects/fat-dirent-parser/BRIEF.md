# fat-dirent-parser

## Goal

Parse FAT 8.3 short names and starting clusters from synthetic directory-entry fixtures.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/fat-dirent-parser/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] decodes short names; skips deleted (0xE5)
- [ ] assembles cluster high/low + size
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Module 05
