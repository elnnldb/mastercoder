# 02 — NFC secure element sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

APDUs and status words are the SE ABI.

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

- `02-01` — SELECT APDU
- `02-02` — Status words

```bash
make lab ID=02-01
```

## Checkpoint

1. What is Lc?
2. Map 6D00.

## Standards

- **PRIMARY:** ISO/IEC 7816; GlobalPlatform Card Specification
- See also track [REFERENCES.md](../REFERENCES.md)
