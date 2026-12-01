# 12 — PDB disruption gate

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

PodDisruptionBudget minAvailable blocks voluntary disruption when floor would breach.

## Diagram

```text
  healthy pods = H
  minAvailable = M
       │
       ▼
  disruption allowed iff H-1 ≥ M
```

## Labs

- `12-01` — Min available (`lab_12_01_min_available`)
- `12-02` — Disruption allowed (`lab_12_02_disruption_allowed`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes PodDisruptionBudget minAvailable
- See also track [REFERENCES.md](../REFERENCES.md)
