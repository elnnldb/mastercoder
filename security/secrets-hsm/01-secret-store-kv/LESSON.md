# 01 — Secret store KV

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

KV secret stores address secrets by path with versioned values so rotation does not rewrite history. Reading “latest” without a version or lease mindset races rotations and leaves stale credentials in long-lived clients—the failure mode Vault-style designs encode.

## Mental model

Path → versioned secret values.

## Diagram

```text
  client
    │  put secret/app/db  value=...
    ▼
  ┌────────────────────────────────┐
  │ path: secret/app/db            │
  │   v1 ──► {..}   (superseded)   │
  │   v2 ──► {..}   ◄── current    │
  │   lease / TTL metadata         │
  └────────────────────────────────┘
    │
    │  get path [@version | latest]
    ▼
  value + version (+ renew/revoke lease)
```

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
