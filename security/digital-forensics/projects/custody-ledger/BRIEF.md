# custody-ledger

## Goal

Append-only custody ledger with transfer audit trail for labeled evidence IDs.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/custody-ledger/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] append-only log; rewrites rejected
- [ ] transfer gate requires current custodian
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Modules 00–01
