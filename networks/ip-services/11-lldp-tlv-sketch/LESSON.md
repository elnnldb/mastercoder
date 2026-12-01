# 11 — LLDP TLV sketch

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

LLDP TLV sketch.

## Labs

- `11-01` — LLDP TLV header (`lab_11_01_tlv_header`)
- `11-02` — Chassis / Port ID sketch (`lab_11_02_chassis_port_id`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** IEEE 802.1AB / **RFC 7042** notes — LLDP TLV
- See also track [REFERENCES.md](../REFERENCES.md)
