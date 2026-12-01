# 02 — SAN / EKU extensions

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

SAN DNS/URI names and EKU OID gates for serverAuth / clientAuth.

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

- `02-01` — SAN DNS/URI (`lab_02_01_san_dns_uri`)
- `02-02` — EKU auth gates (`lab_02_02_eku_auth_gates`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 subjectAltName / extKeyUsage
- See also track [REFERENCES.md](../REFERENCES.md)
