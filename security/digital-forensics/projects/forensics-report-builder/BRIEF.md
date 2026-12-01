# forensics-report-builder

## Goal

Build findings with evidence refs + confidence, then seal an export package via hash manifest.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/forensics-report-builder/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] findings validate (DF- id, EV- refs)
- [ ] publish gate on Medium/High confidence
- [ ] seal requires authority + custody + manifest
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Modules 16–17
