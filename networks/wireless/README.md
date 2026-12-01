# Wireless Master — hardcore contactless + RF stacks track

Become expert at **wireless protocol mental models** in portable C11: RF budgets,
NFC/ISO14443 sketches, SE APDUs, BLE GAP/GATT, pairing concepts, 802.11 management
headers, association/roam, coexistence, power/latency, defensive threat awareness,
HAL ports, golden PDU tests, production retries, and firmware delivery — all
**host-runnable** via `sim/` (no phones/radios required).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Sim: [`sim/`](./sim/)

## How to use

1. One module at a time.
2. `LESSON.md` → study lab → `make lab ID=XX-YY` → blank and re-type.
3. Track in `progress/TRACK.md`.
4. Capstones in [`projects/`](./projects/).

```bash
cd mastercoder/wireless
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [RF mindset](./00-rf-mindset/) | Spectrum, range, duty |
| 01 | [NFC ISO14443](./01-nfc-iso14443-sketch/) | UID + NDEF |
| 02 | [NFC SE](./02-nfc-secure-element-sketch/) | APDU + SW |
| 03 | [BLE GAP/GATT](./03-ble-gap-gatt/) | Adv + attrs |
| 04 | [Pairing sketch](./04-ble-pairing-bonding-sketch/) | SM + LESC labels |
| 05 | [802.11 frames](./05-wifi-80211-frames/) | Beacon + RSN IE |
| 06 | [Assoc/roam](./06-wifi-assoc-roam-sketch/) | SM + candidate |
| 07 | [Coexistence](./07-coexistence-interference/) | Collisions |
| 08 | [Power/latency](./08-power-latency-tradeoffs/) | Interval/batch |
| 09 | [Security threats](./09-security-threats/) | Defensive heuristics |
| 10 | [Architecture HAL](./10-architecture-hal/) | Radio ports |
| 11 | [XP testing](./11-xp-testing/) | Golden PDUs |
| 12 | [Production](./12-production-issues/) | Retry + queue drop |
| 13 | [Delivery](./13-toolchain-delivery/) | Tags + CRC |

## Rules

- Host sim teaches framing and state — not RF compliance or crypto attacks.
- Pairing/WPA labs are **concepts and headers only** — no cracking.
- Security module is defensive awareness (relay/spoof detection sketches).

Companion: [`../card-channels/`](../card-channels/) (ISO 7816/APDU/SWP/SPI/UART/GPI depth).
