# IP services — hardcore **classic networking protocols** (Rust)

Become expert at **classic IP services / control-plane protocols** in Rust:
control-plane vs data-plane mindset, ICMP echo type/code/checksum sketches,
DNS headers + QNAME compression + A/AAAA RDATA, DNSSEC RRSIG *fields as data*
(no forge), DHCPv4 discover/offer TLV, DHCPv6 solicit/advertise sketch,
NTP LI/VN/mode/timestamps, BGP OPEN/KEEPALIVE + UPDATE NLRI prefix encode,
SNMP BER OID/GET light, LLDP TLV, light OSPF Hello, validation caps against
count/length bombs, golden encode→decode roundtrips, and an RFC conformance
matrix gate — all **host-testable with golden bytes** (no live network).

> Companion to [`../protocols/`](../protocols/) (HTTP/WS/MQTT/SIP) and
> [`../networking/`](../networking/) (packets). Defensive only — structure,
> validation, fail-closed parse. **No** amplification / DDoS recipes.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networks/ip-services
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [IP services mindset](./00-ip-services-mindset/) | Control-plane vs data-plane; fail-closed |
| 01 | [ICMP echo parse](./01-icmp-echo-parse/) | Type/code + checksum sketch |
| 02 | [DNS message header](./02-dns-message-header/) | ID/flags/qdcount |
| 03 | [DNS question/answer](./03-dns-question-answer/) | QNAME compress + A/AAAA |
| 04 | [DNSSEC RRSIG sketch](./04-dnssec-rrsig-sketch/) | RRSIG fields as data |
| 05 | [DHCP discover/offer](./05-dhcp-discover-offer/) | op/htype/xid + options TLV |
| 06 | [DHCPv6 solicit/advertise](./06-dhcpv6-solicit-advertise-sketch/) | Msg-type + option TLV |
| 07 | [NTP packet](./07-ntp-packet/) | LI/VN/mode + timestamps |
| 08 | [BGP OPEN/KEEPALIVE](./08-bgp-open-keepalive-sketch/) | Marker/len/type + OPEN |
| 09 | [BGP UPDATE NLRI](./09-bgp-update-nlri-sketch/) | Prefix encode / NLRI |
| 10 | [SNMP BER GET](./10-snmp-ber-get-sketch/) | OID TLV + GET sketch |
| 11 | [LLDP TLV](./11-lldp-tlv-sketch/) | TLV header + IDs |
| 12 | [OSPF Hello](./12-ospf-hello-sketch/) | Header + Hello fields |
| 13 | [Validation caps](./13-validation-caps-bombs/) | QDCOUNT / option length caps |
| 14 | [Goldens roundtrip](./14-goldens-roundtrip/) | Encode→decode goldens |
| 15 | [Conformance matrix](./15-delivery-conformance-matrix/) | RFC checklist gate |

## Rules

- Rust only; domain track policy.
- Host tests only — golden bytes; no live network required.
- Real wire-format sketches in labs (headers, TLV, NLRI, BER light).
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive focus — no amplification attack PoCs / DDoS recipes.
