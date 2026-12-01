# 02 — Lease / TTL renew

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Leases expire; renew only while valid and within max TTL.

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

- `02-01` — Lease expire gate (`lab_02_01_lease_expire`)
- `02-02` — Lease renew gate (`lab_02_02_lease_renew`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Vault lease/TTL (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
