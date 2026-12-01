# 02 — DNS message header

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

DNS message header.

## Labs

- `02-01` — ID and flags (`lab_02_01_id_flags`)
- `02-02` — QDCOUNT / ANCOUNT (`lab_02_02_qdcount_ancount`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 1035** DNS message header — ID/flags/counts
- See also track [REFERENCES.md](../REFERENCES.md)
