# IoT + Operational Technology — hardcore MasterCoder track

Become dangerous with **device identity, MQTT fakes, edge, OTA, PLC scan/Modbus/OPC UA sketches, safety, Purdue zones, fleet — defensive/educational only.**

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind.

```bash
cd mastercoder/iot-ot
python3 -m venv .venv && source .venv/bin/activate
pip install pytest pytest-asyncio
make test
make lab 00
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [iot vs ot mindset](./00-iot-vs-ot-mindset/) | see LESSON.md |
| 01 | [device identity provisioning](./01-device-identity-provisioning/) | see LESSON.md |
| 02 | [mqtt telemetry](./02-mqtt-telemetry/) | see LESSON.md |
| 03 | [edge gateway sketch](./03-edge-gateway-sketch/) | see LESSON.md |
| 04 | [time series buffers](./04-time-series-buffers/) | see LESSON.md |
| 05 | [ota device update sketch](./05-ota-device-update-sketch/) | see LESSON.md |
| 06 | [ot plc scan cycle sketch](./06-ot-plc-scan-cycle-sketch/) | see LESSON.md |
| 07 | [ot modbus sketch](./07-ot-modbus-sketch/) | see LESSON.md |
| 08 | [ot opcua mental model](./08-ot-opcua-mental-model/) | see LESSON.md |
| 09 | [safety interlocks](./09-safety-interlocks/) | see LESSON.md |
| 10 | [airgap zones purdue](./10-airgap-zones-purdue/) | see LESSON.md |
| 11 | [protocols security](./11-protocols-security/) | see LESSON.md |
| 12 | [anomaly basics](./12-anomaly-basics/) | see LESSON.md |
| 13 | [architecture digital twin sketch](./13-architecture-digital-twin-sketch/) | see LESSON.md |
| 14 | [xp testing hardware in loop fake](./14-xp-testing-hardware-in-loop-fake/) | see LESSON.md |
| 15 | [production issues](./15-production-issues/) | see LESSON.md |
| 16 | [compliance logging](./16-compliance-logging/) | see LESSON.md |
| 17 | [delivery fleet](./17-delivery-fleet/) | see LESSON.md |

## Capstones

See [`projects/`](./projects/).

## Rules

- Why > trivia. Fakes teach mental models — not production Redis/Kafka/PLC vendors.
- Delivery guarantees and safety defaults are deliberate choices, not defaults you inherit.
- Defensive / educational only for OT protocol labs.
