# 05 — Wi-Fi 802.11 frames

Parse beacons/probes; detect RSN headers only.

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

- `05-01` — Beacon parse
- `05-02` — WPA2 header flags

```bash
make lab ID=05-01
```

## Checkpoint

1. Where is BSSID in the mgmt header sketch?
2. Which IE id marks RSN?

## Standards

- **PRIMARY:** IEEE 802.11 (WLAN)
- See also track [REFERENCES.md](../REFERENCES.md)
