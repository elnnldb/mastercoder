# 02 — Readiness probe contract

> **FIDELITY:** Host façade of Service endpoints exclusion — not a live kube-proxy dataplane.

## Mental model

Failed readiness removes the instance from load balancing — no restart.

## Diagram

```text
probe tick
     │
OK? ──no──► fail++ ≥ threshold → ready=false
 │                              │
yes                             ▼
 │                     exclude from LB / endpoints
 ▼
success++ ≥ threshold → ready=true → include
```

## Labs

- `02-01` — Readiness fail → remove from LB (`lab_02_01_readiness_lb_exclude`)
- `02-02` — Success threshold gate (`lab_02_02_success_threshold_gate`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Kubernetes probes (readiness); companion networks/api-gateway health**
- Full map: [REFERENCES.md](../REFERENCES.md)
