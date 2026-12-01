# IoT + Operational Technology — hardcore MasterCoder track

Become dangerous with **device identity, MQTT fakes, edge, OTA, PLC scan/Modbus/OPC UA sketches, safety, Purdue zones, fleet — defensive/educational only.**

Language: **Rust** (cargo workspace).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind.

```bash
cd mastercoder/iot-ot
cargo test --workspace --lib
make test
make lab 00
./scripts/run-lab.sh 00-01
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [iot vs ot mindset](./00-iot-vs-ot-mindset/) | IT/OT boundary + safety priority |
| 01 | [device identity provisioning](./01-device-identity-provisioning/) | identity + claim token |
| 02 | [mqtt telemetry](./02-mqtt-telemetry/) | broker fake + QoS sketch |
| 03 | [edge gateway sketch](./03-edge-gateway-sketch/) | protocol bridge + buffer |
| 04 | [time series buffers](./04-time-series-buffers/) | ring buffer + downsample |
| 05 | [ota device update sketch](./05-ota-device-update-sketch/) | A/B slots + signed manifest |
| 06 | [ot plc scan cycle sketch](./06-ot-plc-scan-cycle-sketch/) | I/O image + scan cycle |
| 07 | [ot modbus sketch](./07-ot-modbus-sketch/) | build/parse ADU (educational) |
| 08 | [ot opcua mental model](./08-ot-opcua-mental-model/) | address space + browse/read |
| 09 | [safety interlocks](./09-safety-interlocks/) | fail-safe + interlock chain |
| 10 | [airgap zones purdue](./10-airgap-zones-purdue/) | Purdue levels + cross-zone |
| 11 | [protocols security](./11-protocols-security/) | authn tags + topic allowlist |
| 12 | [anomaly basics](./12-anomaly-basics/) | hysteresis + rolling z-score |
| 13 | [architecture digital twin sketch](./13-architecture-digital-twin-sketch/) | twin + desired/reported |
| 14 | [xp testing hardware in loop fake](./14-xp-testing-hardware-in-loop-fake/) | HIL fake + golden frames |
| 15 | [production issues](./15-production-issues/) | flaky retry + clock/backlog |
| 16 | [compliance logging](./16-compliance-logging/) | audit trail + hash chain |
| 17 | [delivery fleet](./17-delivery-fleet/) | twin registry + rollout waves |

## Capstones

See [`projects/`](./projects/).

## Rules

- Why > trivia. Fakes teach mental models — not production brokers/PLC vendors.
- Defensive / educational only for OT protocol labs.
