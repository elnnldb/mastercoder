# 01 — X.509 TBS fields sketch

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

TBSCertificate fields as structs; invent small TLV byte arrays to parse.

## Labs

- `01-01` — TBS structs (`lab_01_01_tbs_structs`)
- `01-02` — TLV parse sketch (`lab_01_02_tlv_parse_sketch`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** RFC 5280 §4 TBSCertificate
- See also track [REFERENCES.md](../REFERENCES.md)
