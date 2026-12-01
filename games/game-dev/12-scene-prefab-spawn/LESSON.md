# 12 — Scene prefab spawn

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Prefab template → spawn entities.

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

- `12-01` — Prefab template (`lab_12_01_prefab_template`)
- `12-02` — Spawn from prefab (`lab_12_02_spawn_entities`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** glTF 2.0 scenes/nodes (Khronos) / prefab practice
- See also track [REFERENCES.md](../REFERENCES.md)
