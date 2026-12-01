# 06 — Wi-Fi assoc / roam sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Association and roam policy as explicit state + RSSI rules.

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

- `06-01` — Assoc SM
- `06-02` — Roam candidate

```bash
make lab ID=06-01
```

## Checkpoint

1. Why timeout is a first-class event?
2. What is a roam margin?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** IEEE 802.11 (association / roaming)
- See also track [REFERENCES.md](../REFERENCES.md)
