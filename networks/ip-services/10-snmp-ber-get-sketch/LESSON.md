# 10 — SNMP BER GET sketch

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

SNMP BER GET sketch.

## Labs

- `10-01` — OID TLV sketch (ASN.1 light) (`lab_10_01_oid_tlv_sketch`)
- `10-02` — BER length + GET PDU sketch (`lab_10_02_ber_get_pdu_sketch`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 3416** SNMP; BER/ASN.1 light — OID TLV + GET sketch
- See also track [REFERENCES.md](../REFERENCES.md)
