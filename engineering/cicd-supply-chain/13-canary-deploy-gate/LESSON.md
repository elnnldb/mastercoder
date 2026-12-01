# 13 — Canary deploy gate

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Canary promotion requires metrics under error/p99 thresholds.

## Mental model

metrics threshold

## Diagram

```text
  canary traffic
        │
        ▼
   metrics (error_rate, p99)
        │
        ▼
   within threshold? ──no──► HOLD
        │ yes
        ▼
     PROMOTE
```

## Labs

- `13-01` — Metrics threshold (`lab_13_01_metrics_threshold`)
- `13-02` — Canary gate (`lab_13_02_canary_gate`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Progressive delivery / canary industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
