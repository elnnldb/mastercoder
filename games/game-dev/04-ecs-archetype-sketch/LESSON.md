# 04 — ECS archetype sketch

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Entity id + sparse components map sketch.

## Labs

- `04-01` — Entity id allocator (`lab_04_01_entity_id`)
- `04-02` — Sparse component store (`lab_04_02_sparse_components`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Data-Oriented Design (Mike Acton) / Unity DOTS concepts
- See also track [REFERENCES.md](../REFERENCES.md)
