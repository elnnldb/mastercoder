# 03 — Dynamic credentials sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Issue short-lived credentials; revoke ends validity immediately.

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

- `03-01` — Issue short-lived credential (`lab_03_01_issue_short_lived`)
- `03-02` — Revoke credential (`lab_03_02_revoke_credential`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault dynamic secrets (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
