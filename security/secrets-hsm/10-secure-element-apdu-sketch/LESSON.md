# 10 — Secure Element APDU sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

SELECT/VERIFY APDU framing as synthetic byte catalogs — not attack sequences.

## Diagram

```text
  Reader / Phone                 Tag / SE / Peer
       │                              │
       │  RF / ISO14443 / ATT         │
       │─────────────────────────────►│
       │  APDU / GATT response        │
       │◄─────────────────────────────│
```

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
