# 05 — DHCP discover/offer

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

DHCP discover/offer.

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

- `05-01` — op / htype / xid (`lab_05_01_op_htype_xid`)
- `05-02` — DHCP options TLV (`lab_05_02_options_tlv`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 2131** DHCP; options **RFC 2132** — op/htype/xid + TLV
- See also track [REFERENCES.md](../REFERENCES.md)
