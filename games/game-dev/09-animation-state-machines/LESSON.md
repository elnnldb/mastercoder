# 09 — Animation state machines

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Clip states + transitions.

## Diagram

```text
  Idle ──► Walk ──► Run
    ▲        │       │
    └────────┴───────┘  (transitions on input / events)
           │
           ▼
         Attack / Hit
```

## Labs

- `09-01` — Clip states (`lab_09_01_clip_states`)
- `09-02` — State transitions (`lab_09_02_transitions`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** glTF 2.0 animation overview (Khronos) / FSM practice
- See also track [REFERENCES.md](../REFERENCES.md)
