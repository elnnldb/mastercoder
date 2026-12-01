# 01 — Liveness probe contract

> **FIDELITY:** Host façade of kubelet liveness — not a real container runtime restart.

## Mental model

Failed liveness past threshold requests restart — process is stuck, not just busy.

## Diagram

```text
probe tick
     │
initialDelay?
     │ no
     ▼
OK? ──yes──► reset failures → Healthy
 │
no
 │
 ▼
consecutive++ ≥ failureThreshold?
     │ yes
     ▼
Restart (policy gate)
```

## Labs

- `01-01` — Liveness fail → restart action (`lab_01_01_liveness_restart_action`)
- `01-02` — Failure threshold gate (`lab_01_02_failure_threshold_gate`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Kubernetes probes (liveness); companion systems/containers-k8s**
- Full map: [REFERENCES.md](../REFERENCES.md)
