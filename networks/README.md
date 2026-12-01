# Networks

Packets, app-layer protocols, classic IP services, messaging/SMSC, wireless
(NFC/BLE/Wi-Fi), API gateway core, defensive firewall/proxy control-plane sketches,
WebRTC real-time media/data peer engineering, and authorized DPI pipeline
(parse/inspect/rewrite/crypto boundaries).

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
| [`webrtc/`](./webrtc/) | SDP/ICE → RTP/RTCP → jitter/NACK → SFU → BWE → call QoS | [START_HERE](./webrtc/START_HERE.md) |
| [`dpi-pipeline/`](./dpi-pipeline/) | Authorized DPI: lossless parse → inspect/rewrite → TLS/AEAD policy | [START_HERE](./dpi-pipeline/START_HERE.md) |
| [`rpc/`](./rpc/) | JSON-RPC/gRPC: correlation, deadlines, retry/shed, breaker (SOLID) | [START_HERE](./rpc/START_HERE.md) |
| [`p2p/`](./p2p/) | Peer/gossip/DHT/bitfield/reputation (SOLID) | [START_HERE](./p2p/START_HERE.md) |
| [`enterprise-wire/`](./enterprise-wire/) | P0–P2: RADIUS/SOCKS5/RESP/VXLAN/DoH/Syslog/ACME/LDAP/SMB2/NETCONF/Postgres | [START_HERE](./enterprise-wire/START_HERE.md) |
| [`socket-programming/`](./socket-programming/) | Berkeley/POSIX sockets spine | [START_HERE](./socket-programming/START_HERE.md) |
| [`card-channels/`](./card-channels/) | ISO 7816 ATR/APDU → T=0/T=1 → SWP/SPI/UART/GPI → GlobalPlatform (SOLID) | [START_HERE](./card-channels/START_HERE.md) |

Hub: [`../README.md`](../README.md)
