# 07 — HSM PKCS#11 session

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Open session → login → find key by label (mental model API).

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

- `07-01` — Open + login session (`lab_07_01_open_login`)
- `07-02` — Find key by label (`lab_07_02_find_key_by_label`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** PKCS#11
- See also track [REFERENCES.md](../REFERENCES.md)
