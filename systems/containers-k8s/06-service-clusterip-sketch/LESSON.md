# 06 — Service ClusterIP sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Services select pods by labels and materialize endpoints behind a stable ClusterIP.

## Diagram

```text
  Service.selector ──match──► Pod.labels
       │
       ▼
  Endpoints / EndpointSlice
       │
  ClusterIP → load-balance ready pods
```

## Labs

- `06-01` — Selector match (`lab_06_01_selector_match`)
- `06-02` — Endpoints build (`lab_06_02_endpoints_build`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes Service / Endpoints / label selectors
- See also track [REFERENCES.md](../REFERENCES.md)
