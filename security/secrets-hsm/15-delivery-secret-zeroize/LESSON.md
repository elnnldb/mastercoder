# 15 — Delivery: secret zeroize

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Zeroize-on-drop for secret buffers; CI gate fails on high-entropy secret-like strings.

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

- `15-01` — Zeroize-on-drop pattern (`lab_15_01_zeroize_on_drop`)
- `15-02` — CI secret-scan gate sketch (`lab_15_02_ci_secret_scan_gate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Secure memory hygiene; CI secret scanning
- See also track [REFERENCES.md](../REFERENCES.md)
