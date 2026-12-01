# 04 — BLE pairing / bonding sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Concepts only — state machines and IO-cap labels, no cracking.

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

- `04-01` — Pairing SM
- `04-02` — Legacy vs LESC

```bash
make lab ID=04-01
```

## Checkpoint

1. Name the pairing phases.
2. When is Just Works expected under LESC?

## Standards

- **PRIMARY:** Bluetooth Core Specification (Security Manager)
- See also track [REFERENCES.md](../REFERENCES.md)
