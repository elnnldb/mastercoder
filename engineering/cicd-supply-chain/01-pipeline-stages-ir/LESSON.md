# 01 — Pipeline stages IR

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

A typed stage IR (checkout→build→test→scan→sign→deploy) makes order enforceable. Out-of-order graphs skip security gates in production reviews.

## Mental model

checkout → build → test → scan → sign → deploy

## Diagram

```text
  checkout → build → test → scan → sign → deploy
       │         │       │      │      │       │
       └─────────┴───────┴──────┴──────┴───────┘
                    validate order (non-decreasing)
```

## Labs

- `01-01` — Stage IR enum (`lab_01_01_stage_ir`)
- `01-02` — Stage order validate (`lab_01_02_stage_order_validate`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** CI/CD industry practice — staged delivery IR
- See also track [REFERENCES.md](../REFERENCES.md)
