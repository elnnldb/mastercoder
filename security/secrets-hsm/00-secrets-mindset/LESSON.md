# 00 — Secrets mindset

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Classify secret vs key vs cert; never log secrets.

## Diagram

```text
  secret request
       │
       ▼
  HSM / vault seal
       │
       ▼
  short-lived lease
       │
       ▼
  use + renew / revoke
```

## Labs

- `00-01` — Secret vs key vs cert (`lab_00_01_secret_vs_key_vs_cert`)
- `00-02` — Never log secrets (`lab_00_02_never_log_secrets`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** NIST SP 800-57 — secret/key/cert hygiene
- See also track [REFERENCES.md](../REFERENCES.md)
