# 06 — Transit sign / verify sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Sign/verify via key id as request/result structs — no raw private key export.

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

- `06-01` — Sign request struct (`lab_06_01_sign_request`)
- `06-02` — Verify request / result (`lab_06_02_verify_request`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault transit sign (industry); NIST SP 800-57
- See also track [REFERENCES.md](../REFERENCES.md)
