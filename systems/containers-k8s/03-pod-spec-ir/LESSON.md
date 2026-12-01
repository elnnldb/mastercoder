# 03 — Pod spec IR

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

A PodSpec IR lists containers, ports, and env — validate before anything schedules.

## Diagram

```text
  PodSpec IR
    containers[]
      name, image, ports[], env[]
    │
    ├── validate unique names / ports
    └── materialize runtime view
```

## Labs

- `03-01` — Containers & ports (`lab_03_01_containers_ports`)
- `03-02` — Env vars (`lab_03_02_env_vars`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes API — PodSpec containers, ports, env
- See also track [REFERENCES.md](../REFERENCES.md)
