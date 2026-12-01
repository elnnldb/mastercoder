# 07 — Ingress path route sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Ingress maps host + path rules onto backend Services.

## Diagram

```text
  HTTP request
    Host: api.example
    Path: /v1/users
       │
       ├── host match?
       └── path prefix / exact?
              ▼
         backend Service:port
```

## Labs

- `07-01` — Path prefix route (`lab_07_01_path_prefix_route`)
- `07-02` — Host route (`lab_07_02_host_route`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes Ingress path/host routing
- See also track [REFERENCES.md](../REFERENCES.md)
