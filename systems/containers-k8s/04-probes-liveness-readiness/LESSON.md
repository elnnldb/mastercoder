# 04 — Probes liveness/readiness

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Liveness restarts; readiness controls traffic; both are thresholded health checks.

## Diagram

```text
  kubelet probe loop
       │
       ├── liveness  fail ──► restart container
       └── readiness fail ──► remove from endpoints
  (initialDelay → period → failureThreshold)
```

## Labs

- `04-01` — Liveness probe (`lab_04_01_liveness_probe`)
- `04-02` — Readiness probe (`lab_04_02_readiness_probe`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes probes (liveness/readiness) API concepts
- See also track [REFERENCES.md](../REFERENCES.md)
