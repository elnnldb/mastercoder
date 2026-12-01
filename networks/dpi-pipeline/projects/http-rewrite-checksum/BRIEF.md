# http-rewrite-checksum

## Goal

Host rewrite on copy + IPv4 header checksum repair

## Run

```bash
cd projects/http-rewrite-checksum
cargo test
```

AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.

## Acceptance

- [x] Tests with `cargo test`
- [x] Fail-closed / explicit drops where applicable
- [x] Synthetic fixtures only — no unauthorized sniffing / MITM kits
- [x] Ethics: authorized lab / network defense only

## Depends

Modules 07-08.
