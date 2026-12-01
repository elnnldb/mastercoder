# 01 — ICMP echo parse

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

ICMP echo parse.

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

- `01-01` — Type/code parse (`lab_01_01_type_code`)
- `01-02` — Checksum sketch (`lab_01_02_checksum_sketch`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 792** ICMP — type/code + checksum sketch
- See also track [REFERENCES.md](../REFERENCES.md)
