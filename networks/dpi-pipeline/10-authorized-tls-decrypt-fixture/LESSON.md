# 10 — AUTHORIZED LAB KEY ONLY — decrypt synthetic app-data fixture

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Decrypt synthetic TLS app-data fixture with AUTHORIZED LAB KEY ONLY.

## Diagram

```text
  synthetic record + LAB_KEY_ID
       │ key marked authorized_lab_only?
       ▼ yes
  teaching decrypt → plaintext fixture
       ▲ NEVER production MITM / cert forge
```

## Labs

- `10-01` — AUTHORIZED LAB KEY fixture gate (`lab_10_01_lab_key_fixture`)
- `10-02` — Decrypt synthetic app-data (`lab_10_02_decrypt_app_data_fixture`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 8446 record framing + authorized lab-key decrypt (fixture only)
- See also track [REFERENCES.md](../REFERENCES.md)
