# 01 — Secret store KV

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Path → versioned secret values.

## Labs

- `01-01` — Path → secret put/get (`lab_01_01_path_put_get`)
- `01-02` — Versioned secret history (`lab_01_02_versioned_secret`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault-style KV (industry); NIST SP 800-57
- See also track [REFERENCES.md](../REFERENCES.md)
