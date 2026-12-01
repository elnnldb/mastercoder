# 12 — Bandwidth estimate sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Loss drives target bitrate down; output is clamped to min/max.

## Mental model

loss → target bitrate

## Diagram

```text
  loss_ratio
        │
        ▼
   target_bitrate adjust
        │
        ▼
   clamp(min, max)
```

## Labs

- `12-01` — Loss → bitrate (`lab_12_01_loss_to_bitrate`)
- `12-02` — Bitrate clamp (`lab_12_02_bitrate_clamp`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** WebRTC GCC / BWE industry practice (sketch)
- See also track [REFERENCES.md](../REFERENCES.md)
