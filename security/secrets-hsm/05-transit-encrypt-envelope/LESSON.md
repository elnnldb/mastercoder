# 05 — Transit encrypt envelope

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Apps encrypt via transit key id; ciphertext is an envelope, not raw key use.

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

- `05-01` — Encrypt request via transit key id (`lab_05_01_encrypt_via_key_id`)
- `05-02` — Envelope ciphertext struct (`lab_05_02_envelope_ciphertext`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault transit (industry); RFC 7516 JWE high-level
- See also track [REFERENCES.md](../REFERENCES.md)
