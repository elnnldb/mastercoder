# alert-router

## Goal

Expr/`for` fire → severity → pager/ticket

## Run

```bash
cd projects/alert-router
cargo test
```

## Acceptance

- [x] For-duration gate
- [x] Severity routing
- [x] Critical → pager; warning → ticket
- [x] FIDELITY: routing sketch

## Depends

Modules 11, 12.
