# 10 — Error budget burn

> **FIDELITY:** Burn-rate arithmetic sketch — not vendor multi-window alerting product.

## Mental model

Error budget = 1 − target; burn rate maps remaining budget to severity.

## Diagram

```text
budget = 1 - target
burn = bad / budget_allowance
     │
     ├─ burn ≥ 14.4 → page (critical)
     ├─ burn ≥ 6    → ticket (warning)
     └─ else        → ok
```

## Labs

- `10-01` — Burn rate (`lab_10_01_burn_rate`)
- `10-02` — Burn → alert severity (`lab_10_02_burn_to_severity`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Google SRE workbook (error budgets / burn rates)**
- Full map: [REFERENCES.md](../REFERENCES.md)
