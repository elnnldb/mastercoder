# 15 — Call quality metrics

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Delivery QoS uses loss/jitter/RTT inputs to a MOS-like score sketch.

## Mental model

MOS-like score sketch

## Diagram

```text
  loss + jitter + rtt
        │
        ▼
   mos_like score ∈ [1, 5]
        │
        ▼
   call quality report
```

## Labs

- `15-01` — MOS inputs (`lab_15_01_mos_inputs`)
- `15-02` — MOS-like score (`lab_15_02_mos_score_sketch`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** Call quality / MOS industry practice (sketch; not ITU E-model cert)
- See also track [REFERENCES.md](../REFERENCES.md)
