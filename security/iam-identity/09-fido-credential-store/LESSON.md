# 09 — FIDO credential store

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Store credential_id → public_key_handle; advance sign_count only when strictly greater — replay fails closed.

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

- `09-01` — Credential id → pubkey map (`lab_09_01_credential_map`)
- `09-02` — Sign-count replay gate (`lab_09_02_sign_count_gate`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Standards

- **PRIMARY:** W3C WebAuthn signCount — credential store + replay gate
- See also track [REFERENCES.md](../REFERENCES.md)
