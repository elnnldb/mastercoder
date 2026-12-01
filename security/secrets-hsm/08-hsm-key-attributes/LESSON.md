# 08 — HSM key attributes

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Sensitive and extractable flags gate what operations are allowed.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `08-01` — Sensitive flag gate (`lab_08_01_sensitive_flag`)
- `08-02` — Extractable flag gate (`lab_08_02_extractable_flag`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** PKCS#11; FIPS 140-3 high-level
- See also track [REFERENCES.md](../REFERENCES.md)
