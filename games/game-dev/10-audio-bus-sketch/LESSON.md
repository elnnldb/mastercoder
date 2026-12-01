# 10 — Audio bus sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Gain + priority ducking as data.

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

- `10-01` — Bus gain (`lab_10_01_gain`)
- `10-02` — Priority ducking (`lab_10_02_priority_duck`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Industry audio-bus / ducking practice
- See also track [REFERENCES.md](../REFERENCES.md)
