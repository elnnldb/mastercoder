# 06 — OCSP request/response sketch

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

CertID + status good/revoked/unknown as data.

## Labs

- `06-01` — CertID struct (`lab_06_01_cert_id`)
- `06-02` — Status good/revoked/unknown (`lab_06_02_status_good_revoked_unknown`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 6960 OCSP
- See also track [REFERENCES.md](../REFERENCES.md)
