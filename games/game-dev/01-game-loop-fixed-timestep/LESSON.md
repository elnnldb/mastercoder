# 01 — Game loop / fixed timestep

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Accumulator loop with spiral-of-death clamp.

## Labs

- `01-01` — Fixed-timestep accumulator (`lab_01_01_accumulator`)
- `01-02` — Spiral-of-death clamp (`lab_01_02_spiral_clamp`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Glenn Fiedler — Fix Your Timestep!
- See also track [REFERENCES.md](../REFERENCES.md)
