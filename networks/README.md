# Networks

Packets, app-layer protocols, classic IP services, messaging/SMSC, wireless
(NFC/BLE/Wi-Fi), API gateway core, and defensive firewall/proxy control-plane sketches.

| Track | Focus | Start |
|-------|-------|-------|
| [`networking/`](./networking/) | Packets → routing → PCAP → defensive | [START_HERE](./networking/START_HERE.md) |
| [`protocols/`](./protocols/) | HTTP/WS/MQTT/SIP/SSH → golden frames | [START_HERE](./protocols/START_HERE.md) |
| [`ip-services/`](./ip-services/) | DNS/DHCP/NTP/BGP/SNMP/ICMP depth (Rust goldens) | [START_HERE](./ip-services/START_HERE.md) |
| [`messaging/`](./messaging/) | SMPP/SMSC → SMS TPDU → AMQP/MQTT/XMPP → webhooks | [START_HERE](./messaging/START_HERE.md) |
| [`messaging-ext/`](./messaging-ext/) | SMTP/IMAP/MIME → STOMP/NATS/Kafka → FIX/Matrix/IRC/push | [START_HERE](./messaging-ext/START_HERE.md) |
| [`wireless/`](./wireless/) | RF → NFC/SE → BLE → 802.11 → coex | [START_HERE](./wireless/START_HERE.md) |
| [`api-gateway/`](./api-gateway/) | Gateway core: route/auth/limit/breaker (Rust) | [START_HERE](./api-gateway/START_HERE.md) |
| [`firewall-proxy/`](./firewall-proxy/) | ACL/stateful/NAT/zones → proxy/WAF policy sketches (Rust) | [START_HERE](./firewall-proxy/START_HERE.md) |

Hub: [`../README.md`](../README.md)
