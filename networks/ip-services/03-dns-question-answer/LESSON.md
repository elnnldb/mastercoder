# 03 — DNS question/answer

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

DNS question/answer.

## Diagram

```text
  Client                              Service
  │                                   │
  │  query / request
  │──────────────────────────►│
  │                                   │
  │  reply / response
  │◄──────────────────────────│
  │                                   │
```

## Labs

- `03-01` — QNAME + compression pointer sketch (`lab_03_01_qname_compress_sketch`)
- `03-02` — A / AAAA RDATA (`lab_03_02_a_aaaa_rdata`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 1035** §4 — QNAME compression + A/AAAA RDATA
- See also track [REFERENCES.md](../REFERENCES.md)
