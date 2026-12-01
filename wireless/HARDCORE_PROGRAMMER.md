# Hardcore Programmer — Wireless alignment map

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Spectrum bins, PDU layouts, assoc/pair SMs |
| Failure-first | Truncated NDEF, ATT perms, scan flakes, queue drops |
| Ownership | Radio HAL ports, bounded TX queues |
| Testability | Golden ADV/APDU; host sim |
| Delivery | FW tags + CRC gates |
| Security | Defensive relay/spoof heuristics — no offense |

## Non-goals of the host sim

- Real RF compliance / certification
- Cracking WPA/BLE keys
- Phone/NFC hardware
- Exact chip errata
