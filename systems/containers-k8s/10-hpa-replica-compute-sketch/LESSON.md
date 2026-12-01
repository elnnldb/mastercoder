# 10 — HPA replica compute sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Desired replicas ≈ ceil(current * currentUtil / targetUtil), then clamp.

## Diagram

```text
  currentReplicas
  currentCPU%
  targetCPU%
       │
       ▼
  desired = ceil(current * current / target)
       │
       ▼
  clamp(minReplicas, maxReplicas)
```

## Labs

- `10-01` — CPU utilization replicas (`lab_10_01_cpu_utilization_replicas`)
- `10-02` — Clamp min/max (`lab_10_02_clamp_min_max`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes HPA CPU utilization formula (sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
