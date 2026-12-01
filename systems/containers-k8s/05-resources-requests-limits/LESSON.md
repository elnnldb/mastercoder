# 05 — Resources requests/limits

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Requests drive scheduling; limits cap runtime; QoS class follows how they are set.

## Diagram

```text
  requests  ≤  limits   (cpu / memory)
       │
       ├── Guaranteed  requests==limits (all)
       ├── Burstable   some requests set
       └── BestEffort  none set
```

## Labs

- `05-01` — Requests & limits (`lab_05_01_requests_limits`)
- `05-02` — QoS class (`lab_05_02_qos_class`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes resource requests/limits + QoS classes
- See also track [REFERENCES.md](../REFERENCES.md)
