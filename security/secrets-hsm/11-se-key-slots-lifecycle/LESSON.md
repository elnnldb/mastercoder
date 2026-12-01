# 11 — SE key slots lifecycle

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Slots move Empty → Active → Retired; retired keys are unusable.

## Diagram

```text
  empty slot → provision key → active use → retire → zeroize
```

## Labs

- `11-01` — Generate / use slot states (`lab_11_01_generate_use_slot`)
- `11-02` — Retire slot (`lab_11_02_retire_slot`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** GlobalPlatform SE; NIST SP 800-57
- See also track [REFERENCES.md](../REFERENCES.md)
