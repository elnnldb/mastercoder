# 10 — IEEE 1609.2 cert sketch

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Certificate type and ToBeSignedCertificate fields as structs.

## Labs

- `10-01` — Certificate type (`lab_10_01_cert_type`)
- `10-02` — ToBeSigned fields (`lab_10_02_to_be_signed_fields`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** IEEE 1609.2
- See also track [REFERENCES.md](../REFERENCES.md)
