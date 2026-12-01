# 14 — BYOD device trust

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Device posture gates: enrolled, managed, compliant — all required for sensitive access.

## Diagram

```text
  field device / PLC
       │ telemetry / control
       ▼
  gateway / broker
       │
       ▼
  historian / cloud / HMI
  (IT/OT boundary + safety interlocks)
```

## Labs

- `14-01` — Posture flags model (`lab_14_01_posture_flags`)
- `14-02` — Compliant access gate (`lab_14_02_compliant_gate`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** MDM / BYOD posture industry — enrolled / managed / compliant
- See also track [REFERENCES.md](../REFERENCES.md)
