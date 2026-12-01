# 07 — Collision AABB + SAT sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

AABB overlap + SAT for OBB sketch.

## Diagram

```text
  input
       │
       ▼
  update / physics
       │
       ▼
  render
```

## Labs

- `07-01` — AABB overlap (`lab_07_01_aabb_overlap`)
- `07-02` — SAT for OBB sketch (`lab_07_02_sat_obb`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Computational geometry / game physics practice; IEEE 754
- See also track [REFERENCES.md](../REFERENCES.md)
