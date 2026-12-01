# 11 — Alert rule threshold

> **FIDELITY:** Alert rule IR — not a live Alertmanager / Prometheus rule evaluator.

## Mental model

Alert when expr is true continuously for the `for` duration.

## Diagram

```text
expr true?
     │ no → clear pending
    yes
     │
pending_since += Δt
     │
pending ≥ for? ──yes──► FIRE
     │ no
     ▼
  pending
```

## Labs

- `11-01` — Expr threshold (`lab_11_01_expr_threshold`)
- `11-02` — For duration gate (`lab_11_02_for_duration_gate`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Prometheus alerting rules (expr + for)**
- Full map: [REFERENCES.md](../REFERENCES.md)
