# 13 — Netcode snapshot interp

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Tick snapshots + lerp between.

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

- `13-01` — Tick snapshots (`lab_13_01_tick_snapshots`)
- `13-02` — Lerp interpolation (`lab_13_02_lerp_interp`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Valve Source netcode / snapshot interpolation (industry); RFC 3550 timing analogy
- See also track [REFERENCES.md](../REFERENCES.md)
