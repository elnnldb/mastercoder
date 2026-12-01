# 16 — SCIM provision / deprovision

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

SCIM user lifecycle: create → patch → delete (or deactivate); invalid transitions fail closed.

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

- `16-01` — Create + patch (`lab_16_01_create_patch`)
- `16-02` — Delete / deactivate (`lab_16_02_delete_deactivate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** RFC 7643 / RFC 7644 SCIM 2.0 — create / patch / delete
- See also track [REFERENCES.md](../REFERENCES.md)
