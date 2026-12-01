# 03 — Transforms hierarchy

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Local→world via parent chain.

## Labs

- `03-01` — Local to world matrix (`lab_03_01_local_world`)
- `03-02` — Parent-chain world solve (`lab_03_02_parent_chain`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** glTF 2.0 node transforms (Khronos) / scene-graph practice
- See also track [REFERENCES.md](../REFERENCES.md)
