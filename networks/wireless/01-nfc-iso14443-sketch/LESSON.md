# 01 — NFC ISO14443 sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

UID framing and NDEF lengths dominate contactless bugs.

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

- `01-01` — UID framing
- `01-02` — NDEF parse

```bash
make lab ID=01-01
```

## Checkpoint

1. What does SAK tell you?
2. Where does NDEF length live in SR records?

## Standards

- **PRIMARY:** ISO/IEC 14443 (proximity / NFC)
- See also track [REFERENCES.md](../REFERENCES.md)
