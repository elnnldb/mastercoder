# 03 — Red methodology phases (authorized)

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Authorized red phases: pre-engagement → reporting. No exploit steps.

## Diagram

```text
  technique (ATT&CK)
       │
       ├── emulate (authorized)
       └── map detections / gaps
              │
              ▼
         control improvement
```

## Labs

- `03-01` — Authorized phase sequence gate (`lab_03_01_phase_gate`)
- `03-02` — Authorized recon checklist (no exploits) (`lab_03_02_recon_checklist`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** PTES — authorized phases without exploit code
- See also track [REFERENCES.md](../REFERENCES.md)
