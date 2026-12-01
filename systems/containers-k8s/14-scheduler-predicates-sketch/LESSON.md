# 14 — Scheduler predicates sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Nodes must pass resource fit and nodeSelector before scoring.

## Diagram

```text
  Pod requests + nodeSelector
       │
       ▼
  filter nodes:
    ├── allocatable − allocated ≥ request
    └── node labels ⊇ selector
       │
       ▼
  feasible node set
```

## Labs

- `14-01` — Resource fit (`lab_14_01_resource_fit`)
- `14-02` — Node selector (`lab_14_02_node_selector`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes scheduler predicates (resource fit, nodeSelector)
- See also track [REFERENCES.md](../REFERENCES.md)
