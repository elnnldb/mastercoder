# 14 — Goldens roundtrip

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

Goldens roundtrip.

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

- `14-01` — ICMP/DNS encode→decode (`lab_14_01_icmp_dns_roundtrip`)
- `14-02` — NTP/DHCP encode→decode (`lab_14_02_ntp_dhcp_roundtrip`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** Golden encode↔decode fidelity
- See also track [REFERENCES.md](../REFERENCES.md)
