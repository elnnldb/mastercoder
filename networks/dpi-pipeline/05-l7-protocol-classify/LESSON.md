# 05 — port + signature → protocol enum

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

L7 classify: well-known port + payload signature → Proto enum.

## Diagram

```text
  5-tuple.port + payload[:N]
       │
       ├─ port map ──► Proto::Http / Tls / Dns / …
       └─ sig bytes ──► Proto::Http ("GET ") / Proto::Tls (0x16 0x03)
```

## Labs

- `05-01` — Well-known port → Proto (`lab_05_01_port_classify`)
- `05-02` — Payload signature → Proto (`lab_05_02_sig_classify`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** IANA port registry concepts + DPI signature classify (defensive)
- See also track [REFERENCES.md](../REFERENCES.md)
