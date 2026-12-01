# 00 — Ethics & authorization (purple)

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Fail closed: no purple work without written auth + RoE + scope.

## Diagram

```text
  engagement request
       │
       ▼
  written authorization + scope / RoE
       │
       ├── in-scope  → proceed (logging / evidence)
       └── out-of-scope → STOP
```

## Labs

- `00-01` — RoE + written-auth gate (`lab_00_01_roe_gate`)
- `00-02` — Red / blue / purple engagement type (`lab_00_02_engagement_type`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** PTES / org RoE — industry
- See also track [REFERENCES.md](../REFERENCES.md)
