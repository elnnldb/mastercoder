# 05 — Components / systems / queries

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Query filter + system order.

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

- `05-01` — Query filter (`lab_05_01_query_filter`)
- `05-02` — System order (`lab_05_02_system_order`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Data-Oriented Design / ECS industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
