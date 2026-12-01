# 10 — Secure Element APDU sketch

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

SELECT/VERIFY APDU framing as synthetic byte catalogs — not attack sequences.

## Labs

- `10-01` — SELECT APDU framing (`lab_10_01_select_apdu`)
- `10-02` — VERIFY APDU framing (`lab_10_02_verify_apdu`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** GlobalPlatform SE / ISO 7816 concepts
- See also track [REFERENCES.md](../REFERENCES.md)
