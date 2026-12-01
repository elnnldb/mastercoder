# 13 — Rotation dual-write

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

During rotation, seal with current; verify with current+previous.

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

- `13-01` — Dual-active key window (`lab_13_01_dual_active_window`)
- `13-02` — Seal current / verify both (`lab_13_02_seal_current_verify_both`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** NIST SP 800-57 rotation
- See also track [REFERENCES.md](../REFERENCES.md)
