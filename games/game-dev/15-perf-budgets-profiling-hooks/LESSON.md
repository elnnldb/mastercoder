# 15 — Perf budgets / profiling hooks

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Frame timer budget assert.

## Diagram

```text
  failure symptom
       │
       ▼
  reproduce + capture (log / core / bt)
       │
       ▼
  narrow → fix → regression check
```

## Labs

- `15-01` — Frame timer (`lab_15_01_frame_timer`)
- `15-02` — Budget assert (`lab_15_02_budget_assert`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Realtime frame-budget practice; Fix Your Timestep!
- See also track [REFERENCES.md](../REFERENCES.md)
