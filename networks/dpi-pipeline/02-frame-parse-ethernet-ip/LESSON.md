# 02 — exact Ethernet/IPv4 header spans; reject truncated

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Exact header spans; reject truncated frames.

## Diagram

```text
  [ dstMAC 6 | srcMAC 6 | type 2 | payload… ]
       │
       ▼ ethertype 0x0800
  [ ver/ihl | tos | totlen | … | checksum | srcIP | dstIP | options? | payload ]
       ▲ reject if buf < ihl*4 or totlen
```

## Labs

- `02-01` — Ethernet II header span (`lab_02_01_ethernet_header_span`)
- `02-02` — IPv4 header; reject truncated (`lab_02_02_ipv4_header_reject_truncated`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 791 (IPv4) + Ethernet II framing — header layout / length checks
- See also track [REFERENCES.md](../REFERENCES.md)
