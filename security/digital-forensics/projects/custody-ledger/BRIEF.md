# custody-ledger

## Goal

Append-only custody ledger with transfer audit trail for labeled evidence IDs.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Run

```bash
cd projects/custody-ledger
cargo test
```

## Layout

```
projects/custody-ledger/
  Cargo.toml
  src/lib.rs
  fixtures/   # labeled synthetic only
  BRIEF.md
  README.md
```

## Acceptance

- [x] append-only log; rewrites rejected
- [x] transfer gate requires current custodian
- [x] ethics notice in README
- [x] tests pass on synthetic fixtures
- [x] hash chain verify

## Depends

Modules 00–01
