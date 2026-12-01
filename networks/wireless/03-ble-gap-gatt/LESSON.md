# 03 — BLE GAP / GATT

Advertising PDUs and attribute tables are the BLE surface.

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

- `03-01` — Adv PDU parse
- `03-02` — GATT attr table

```bash
make lab ID=03-01
```

## Checkpoint

1. How are AD structures length-prefixed?
2. What does ATT deny on missing read perm?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Bluetooth Core Specification (GAP/GATT)
- See also track [REFERENCES.md](../REFERENCES.md)
