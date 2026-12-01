# 09 — TLS record header only; no plaintext without key

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Parse TLS record boundaries (5-byte header); refuse plaintext without key.

## Diagram

```text
  | type 1 | legacy_ver 2 | length 2 | opaque fragment… |
       ▲ header-only parse
       │
       └─ plaintext decrypt ONLY if authorized key path (mod 10/12)
```

## Labs

- `09-01` — 5-byte TLS record header (`lab_09_01_tls_record_header`)
- `09-02` — Refuse plaintext without key (`lab_09_02_no_plaintext_without_key`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 8446 — TLS record layer framing
- See also track [REFERENCES.md](../REFERENCES.md)
