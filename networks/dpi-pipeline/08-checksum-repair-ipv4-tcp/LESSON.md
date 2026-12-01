# 08 — repair IPv4/TCP checksums after rewrite

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

IPv4 header + TCP checksum repair after payload/header rewrite.

## Diagram

```text
  rewrite Host / length
       │
       ▼
  zero checksum fields → recompute IPv4 hdr csum
       │
       ▼
  TCP csum over pseudo-header + TCP segment
```

## Labs

- `08-01` — IPv4 header checksum (`lab_08_01_ipv4_header_checksum`)
- `08-02` — TCP checksum with pseudo-header (`lab_08_02_tcp_checksum_pseudo`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 791 (IPv4 checksum) + RFC 793 (TCP checksum / pseudo-header)
- See also track [REFERENCES.md](../REFERENCES.md)
