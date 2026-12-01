# 09 — HSM wrap / unwrap

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Wrap produces opaque bytes; unwrap returns a handle, not clear key bytes.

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

- `09-01` — Wrap key to opaque blob (`lab_09_01_wrap_opaque_blob`)
- `09-02` — Unwrap blob to handle (no extract) (`lab_09_02_unwrap_to_handle`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** PKCS#11 wrap; RFC 7516 high-level
- See also track [REFERENCES.md](../REFERENCES.md)
