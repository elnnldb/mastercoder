# slo-budget-calc

## Goal

SLI → SLO compliance → burn → severity

## Run

```bash
cd projects/slo-budget-calc
cargo test
```

## Acceptance

- [x] Availability SLI from counters
- [x] Compliance vs target
- [x] Burn rate → severity
- [x] FIDELITY: arithmetic sketch

## Depends

Modules 08, 09, 10.
