# 05 — CRL parse sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

Revoked serial list + thisUpdate as structures.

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

- `05-01` — Revoked serial list (`lab_05_01_revoked_serial_list`)
- `05-02` — thisUpdate field (`lab_05_02_this_update`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 CertificateList / revokedCertificates
- See also track [REFERENCES.md](../REFERENCES.md)
