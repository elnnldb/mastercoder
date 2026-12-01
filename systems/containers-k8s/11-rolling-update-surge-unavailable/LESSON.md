# 11 — Rolling update surge / unavailable

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

maxSurge and maxUnavailable bound how many pods exist during a rollout.

## Diagram

```text
  desired = N
  maxSurge = S      ⇒ total pods ≤ N+S
  maxUnavailable=U  ⇒ available ≥ N-U
       │
       ▼
  rolling wave respects both caps
```

## Labs

- `11-01` — Max surge (`lab_11_01_max_surge`)
- `11-02` — Max unavailable (`lab_11_02_max_unavailable`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes Deployment rollingUpdate maxSurge / maxUnavailable
- See also track [REFERENCES.md](../REFERENCES.md)
