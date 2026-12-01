# tls-policy-gate

## Goal

SNI/dest decrypt allowlist (fail-closed)

## Run

```bash
cd projects/tls-policy-gate
cargo test
```

AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.

## Acceptance

- [x] Tests with `cargo test`
- [x] Fail-closed / explicit drops where applicable
- [x] Synthetic fixtures only — no unauthorized sniffing / MITM kits
- [x] Ethics: authorized lab / network defense only

## Depends

Modules 12.
