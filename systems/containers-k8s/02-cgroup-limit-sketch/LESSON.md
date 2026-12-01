# 02 — Cgroup limit sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

cgroups enforce hard memory/CPU ceilings; gates compare usage against configured limits.

## Diagram

```text
  container process
       │  memory.current / cpu.usage
       ▼
  cgroup controller
       │  compare vs limit
       ├── under  → allow
       └── over   → gate / OOM / throttle
```

## Labs

- `02-01` — Memory limit gate (`lab_02_01_memory_limit_gate`)
- `02-02` — CPU limit gate (`lab_02_02_cpu_limit_gate`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Linux cgroup v2 memory/CPU controllers; K8s resource limits
- See also track [REFERENCES.md](../REFERENCES.md)
