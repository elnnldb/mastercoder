# 09 — Security threats (defensive)

Relay/MITM awareness and spoofed beacon heuristics — defensive only.

## Diagram

```text
  asset / DFD
       │
       ▼
  STRIDE / abuse cases
       │
       ▼
  controls → verify in CI / review
```

## Labs

- `09-01` — Relay awareness
- `09-02` — Spoofed beacon

```bash
make lab ID=09-01
```

## Checkpoint

1. What RTT budget means?
2. Pinned BSSID mismatch?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** IEEE 802.11i / WPA3; Bluetooth LE Secure Connections
- See also track [REFERENCES.md](../REFERENCES.md)
