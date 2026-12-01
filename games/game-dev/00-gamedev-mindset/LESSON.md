# 00 — Game-dev mindset

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Realtime constraints; 16.67ms frame budget at 60 Hz.

## Diagram

```text
  input
       │
       ▼
  simulate / update
       │
       ▼
  render / present
```

## Labs

- `00-01` — Frame budget 16.67ms (`lab_00_01_frame_budget`)
- `00-02` — Realtime constraint checklist (`lab_00_02_realtime_constraints`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Glenn Fiedler Fix Your Timestep! / realtime frame-budget practice
- See also track [REFERENCES.md](../REFERENCES.md)
