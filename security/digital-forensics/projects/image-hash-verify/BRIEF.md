# image-hash-verify

## Goal

Raw/E01-like meta sketch + SHA-256 verify for synthetic image bags.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/image-hash-verify/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] validate raw meta / E01 header fields
- [ ] digest + verify match/mismatch
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Modules 02–03
