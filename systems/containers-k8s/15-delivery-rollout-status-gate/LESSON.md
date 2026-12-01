# 15 — Delivery rollout status gate

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Rollouts progress until updated/available hit desired; gates fail on timeout or unavailable.

## Diagram

```text
  desired | updated | available | unavailable
       │
       ▼
  Progressing → Complete
       │ fail
       ▼
  TimedOut / Failed gate
```

## Labs

- `15-01` — Rollout progress (`lab_15_01_rollout_progress`)
- `15-02` — Status gate (`lab_15_02_status_gate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes Deployment status / rollout progress (sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
