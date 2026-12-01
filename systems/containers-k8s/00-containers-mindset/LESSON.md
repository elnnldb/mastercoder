# 00 — Containers mindset

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Image = immutable blueprint; container = running instance; pod = co-scheduled unit sharing net/volume.

## Diagram

```text
  OCI Image (immutable layers + config digest)
       │  create / run
       ▼
  Container (pid/ns + mounts + cgroup limits)
       │  scheduled together
       ▼
  Pod ── shared netns / volumes for N containers
```

## Labs

- `00-01` — Image vs container (`lab_00_01_image_vs_container`)
- `00-02` — Pod concept (`lab_00_02_pod_concept`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** OCI Image Spec; Kubernetes Pod concept; CRI runtime vocabulary
- See also track [REFERENCES.md](../REFERENCES.md)
