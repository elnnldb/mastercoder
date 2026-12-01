# 09 — V2X PKI mindset

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

ITS station identity; enrollment cert vs authorization cert.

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

- `09-01` — ITS station (`lab_09_01_its_station`)
- `09-02` — Enrollment vs authorization (`lab_09_02_enrollment_vs_authorization`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** IEEE 1609.2; ETSI ITS concepts
- See also track [REFERENCES.md](../REFERENCES.md)
