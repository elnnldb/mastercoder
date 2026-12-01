# Standards & references — IP services (classic protocols)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-ip-services-mindset` | Control-plane vs data-plane industry practice | Placement + fail-closed |
| `01-icmp-echo-parse` | **RFC 792** ICMP | Type/code + checksum sketch |
| `02-dns-message-header` | **RFC 1035** DNS | ID/flags/counts |
| `03-dns-question-answer` | **RFC 1035** §4 (QNAME, RDATA) | Compression pointer + A/AAAA |
| `04-dnssec-rrsig-sketch` | **RFC 4034** RRSIG | Fields as data — **no** crypto forge |
| `05-dhcp-discover-offer` | **RFC 2131** DHCP; options **RFC 2132** | op/htype/xid + TLV |
| `06-dhcpv6-solicit-advertise-sketch` | **RFC 8415** DHCPv6 | Msg-type + options |
| `07-ntp-packet` | **RFC 5905** NTPv4 | LI/VN/mode + timestamps |
| `08-bgp-open-keepalive-sketch` | **RFC 4271** BGP-4 | Marker/len/type + OPEN/KEEPALIVE |
| `09-bgp-update-nlri-sketch` | **RFC 4271** UPDATE/NLRI | Prefix length encode |
| `10-snmp-ber-get-sketch` | **RFC 3416** SNMP; BER/ASN.1 light | OID TLV + GET sketch |
| `11-lldp-tlv-sketch` | IEEE 802.1AB / **RFC 7042** (ethertype notes) | TLV header + chassis/port |
| `12-ospf-hello-sketch` | **RFC 2328** OSPFv2 | Header + Hello (light) |
| `13-validation-caps-bombs` | Defensive parse practice (counts/lengths) | Fail-closed caps |
| `14-goldens-roundtrip` | Encode↔decode fidelity | Golden vectors |
| `15-delivery-conformance-matrix` | RFC coverage checklist gate | Delivery bar |

Primary anchors:

- **[RFC 792](https://www.rfc-editor.org/rfc/rfc792)** — ICMP
- **[RFC 1035](https://www.rfc-editor.org/rfc/rfc1035)** — Domain Names (DNS)
- **[RFC 4034](https://www.rfc-editor.org/rfc/rfc4034)** — DNSSEC Resource Records (RRSIG fields)
- **[RFC 2131](https://www.rfc-editor.org/rfc/rfc2131)** — DHCP
- **[RFC 8415](https://www.rfc-editor.org/rfc/rfc8415)** — DHCPv6
- **[RFC 5905](https://www.rfc-editor.org/rfc/rfc5905)** — Network Time Protocol Version 4
- **[RFC 4271](https://www.rfc-editor.org/rfc/rfc4271)** — A Border Gateway Protocol 4 (BGP-4)
- **[RFC 3416](https://www.rfc-editor.org/rfc/rfc3416)** — Version 2 of the Protocol Operations for SNMP
- **[RFC 7042](https://www.rfc-editor.org/rfc/rfc7042)** — IANA Considerations / Ethernet (LLDP ethertype notes); IEEE 802.1AB industry
- **[RFC 2328](https://www.rfc-editor.org/rfc/rfc2328)** — OSPF Version 2

Defensive note: labs teach **structure + validation**. They do **not** include
amplification attack PoCs, DDoS recipes, signature forges, or live peering abuse.
