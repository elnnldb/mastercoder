# 14 — Break-glass audit

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Emergency access is gated and always emits a mandatory audit event.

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

- `14-01` — Emergency access gate (`lab_14_01_emergency_access_gate`)
- `14-02` — Mandatory audit event (`lab_14_02_mandatory_audit_event`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Break-glass / privileged access (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
