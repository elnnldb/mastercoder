# 16 — Dual-reader brownout

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

During key rotation, writers dual-write old+new while some readers still hold the old key — revoke too early and those readers brown out hard.

## Mental model

- Writer dual-writes ciphertext under both active keys.
- Stale readers decrypt with the old key during the window.
- After revoke, old-key readers fail closed; new-key readers succeed.

## Diagram

```text
  writer
    │  dual-write
    ├──► seal(old) ──┐
    └──► seal(new) ──┤
                     ▼
                 store
                     │
        ┌────────────┼────────────┐
        ▼            ▼            ▼
   reader(new)  reader(old)   reader(old)
   (ok)         (ok in window) (FAIL after revoke)
```

## Labs

- `16-01` — Dual-write active keys (`lab_16_01_dual_write_active_keys`)
- `16-02` — Stale reader during window; after revoke fails (`lab_16_02_stale_reader_revoke`)

```bash
make lab 16-01
```

## Checkpoint

1. Why dual-write instead of only writing the new key?
2. What does a stale reader experience after revoke?
3. How does this relate to module 13 dual-active verify?

## Standards

- **PRIMARY:** NIST SP 800-57 rotation / dual-control key lifecycle
- See also track [REFERENCES.md](../REFERENCES.md)
