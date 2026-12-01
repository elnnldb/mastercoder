# 06 — OCSP request/response sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

CertID + status good/revoked/unknown as data.

## Diagram

```text
  Root CA (trust anchor)
       │ signs
       ▼
  Intermediate CA
       │ signs
       ▼
  End-entity cert (SAN / EKU)
       │
       ▼
  Verifier: path build + revoke check + purpose
```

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
