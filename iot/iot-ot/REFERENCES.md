# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## IoT / OT

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-iot-vs-ot-mindset` | Industry practice; [IEC 62443](https://www.isa.org/standards-and-publications/isa-standards/isa-iec-62443-series-of-standards) (IACS security) | IoT vs OT framing |
| `01-device-identity-provisioning` | [IEEE 802.1AR](https://standards.ieee.org/ieee/802.1AR/) (DevID); [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) (PKI/X.509) | Identity bootstrap |
| `02-mqtt-telemetry` | [OASIS MQTT v5.0](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html) | Telemetry transport |
| `03-edge-gateway-sketch` | Industry practice (edge gateways); often MQTT/[RFC 7252](https://datatracker.ietf.org/doc/html/rfc7252) CoAP northbound | Protocol bridging |
| `04-time-series-buffers` | Industry practice (TSDB buffering) | Ring buffers / downsample |
| `05-ota-device-update-sketch` | Industry practice; [RFC 9019](https://datatracker.ietf.org/doc/html/rfc9019) (SUIT architecture) for constrained OTA | Signed OTA concepts |
| `06-ot-plc-scan-cycle-sketch` | Industry practice (PLC scan cycle); IEC 61131 concepts | Scan / I/O image |
| `07-ot-modbus-sketch` | [Modbus Application Protocol](https://modbus.org/specs.php) (Modbus.org); Modbus TCP | Function codes — educational sketches |
| `08-ot-opcua-mental-model` | [OPC UA / IEC 62541](https://reference.opcfoundation.org/) | Information model + sessions |
| `09-safety-interlocks` | [IEC 61508](https://www.iec.ch/functional-safety); [ISO 13849](https://www.iso.org/standard/69891.html) concepts | Interlocks ≠ network ACLs |
| `10-airgap-zones-purdue` | Purdue Enterprise Reference Architecture (industry); ISA-95 / IEC 62264 concepts | Zones & conduits |
| `11-protocols-security` | IEC 62443; MQTT over TLS; OPC UA security model | Harden OT protocols |
| `12-anomaly-basics` | Industry practice (process anomaly detection) | Baselines / alerts |
| `13-architecture-digital-twin-sketch` | Industry practice (digital twin patterns) | Twin vs plant |
| `14-xp-testing-hardware-in-loop-fake` | Industry practice (HIL / fake devices) | Safe test beds |
| `15-production-issues` | Industry practice (flaky links, clock skew, brownouts) | Fleet failures |
| `16-compliance-logging` | IEC 62443 logging/audit expectations; industry SIEM practice | Evidence trails |
| `17-delivery-fleet` | Industry practice (fleet rollout / staged OTA) | Delivery at scale |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
