# 06 — DHCPv6 solicit/advertise


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

DHCPv6 solicit/advertise.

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

- `06-01` — Msg-type + transaction-id (`lab_06_01_msg_type_txid`)
- `06-02` — DHCPv6 option TLV sketch (`lab_06_02_option_tlv_sketch`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 8415** DHCPv6 — msg-type + option TLV
- See also track [REFERENCES.md](../REFERENCES.md)
