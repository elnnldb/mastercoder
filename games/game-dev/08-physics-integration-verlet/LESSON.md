# 08 — Physics Verlet integration

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Integrate positions with gravity (Verlet).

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

- `08-01` — Verlet position step (`lab_08_01_verlet_step`)
- `08-02` — Gravity integration (`lab_08_02_gravity`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Verlet / numerical integration practice; IEEE 754
- See also track [REFERENCES.md](../REFERENCES.md)
