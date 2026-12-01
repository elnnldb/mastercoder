# 06 — Input actions mapping

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Raw key → Action enum → pressed/just.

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

- `06-01` — Raw key → Action (`lab_06_01_raw_to_action`)
- `06-02` — Pressed / just-pressed (`lab_06_02_pressed_just`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Industry input-action mapping practice
- See also track [REFERENCES.md](../REFERENCES.md)
