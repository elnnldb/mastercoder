# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Networking

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-osi-tcpip-mindset` | [ISO/IEC 7498-1](https://www.iso.org/standard/20269.html) (OSI); [RFC 1122](https://datatracker.ietf.org/doc/html/rfc1122) | Layer models; Internet host requirements |
| `01-ethernet-frames` | [IEEE 802.3](https://standards.ieee.org/ieee/802.3/) (Ethernet); IANA EtherType registry | MAC + EtherType; not an IETF RFC |
| `02-ipv4-ipv6-headers` | [RFC 791](https://datatracker.ietf.org/doc/html/rfc791) (IPv4); [RFC 8200](https://datatracker.ietf.org/doc/html/rfc8200) (IPv6) | Canonical IP header layouts |
| `03-udp-tcp-segments` | [RFC 768](https://datatracker.ietf.org/doc/html/rfc768) (UDP); [RFC 9293](https://datatracker.ietf.org/doc/html/rfc9293) (TCP; updates RFC 793) | Ports, flags, sequence/ack |
| `04-routing-tables-longest-prefix` | [RFC 4632](https://datatracker.ietf.org/doc/html/rfc4632) (CIDR); LPM = industry practice | Prefix matching for forwarding |
| `05-arp-ndp-sketch` | [RFC 826](https://datatracker.ietf.org/doc/html/rfc826) (ARP); [RFC 4861](https://datatracker.ietf.org/doc/html/rfc4861) (NDP) | Neighbor resolution IPv4/IPv6 |
| `06-nat-firewall-acl-sketch` | [RFC 3022](https://datatracker.ietf.org/doc/html/rfc3022) (NAPT); [RFC 2663](https://datatracker.ietf.org/doc/html/rfc2663) (NAT terminology) | ACL policy is product/industry practice |
| `07-dns-message-parse` | [RFC 1035](https://datatracker.ietf.org/doc/html/rfc1035) (DNS); [RFC 6891](https://datatracker.ietf.org/doc/html/rfc6891) (EDNS(0)) | Wire message format + QNAME |
| `08-tls-record-framing-sketch` | [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) (TLS 1.3) | Record layer framing only in labs |
| `09-pcap-lite` | pcap / pcapng file formats (tcpdump/Wireshark; industry) | Not an IETF RFC; see Wireshark devel docs |
| `10-bpf-filter-sketch` | BSD Packet Filter (McCanne/Jacobson); Linux `bpf(2)` / eBPF docs | Classic BPF filter VM; industry + kernel docs |
| `11-congestion-retransmit-sim` | [RFC 5681](https://datatracker.ietf.org/doc/html/rfc5681) (TCP congestion); [RFC 6298](https://datatracker.ietf.org/doc/html/rfc6298) (RTO) | AIMD / RTO sketches |
| `12-load-balancing-ecmp-sketch` | [RFC 2992](https://datatracker.ietf.org/doc/html/rfc2992) (ECMP analysis); [RFC 6437](https://datatracker.ietf.org/doc/html/rfc6437) (IPv6 Flow Label) | Hash multipath is largely industry practice |
| `13-xp-golden-packets` | Industry practice (golden vectors / differential testing) | Validate against captured or RFC examples |
| `14-production-partial-fail` | Industry practice; TCP reassembly concepts in [RFC 9293](https://datatracker.ietf.org/doc/html/rfc9293) | Budgets and partial assembly |
| `15-security-spoof-detect` | [BCP 38 / RFC 2827](https://datatracker.ietf.org/doc/html/rfc2827); [RFC 3704](https://datatracker.ietf.org/doc/html/rfc3704) | Ingress filtering / anti-spoof guidance |
| `16-delivery-observability` | [RFC 5424](https://datatracker.ietf.org/doc/html/rfc5424) (syslog); OpenTelemetry (industry) | Metrics/spans often industry specs |
| `17-tls-pin-rotation-drill` | [RFC 7469](https://datatracker.ietf.org/doc/html/rfc7469) (pin concepts); [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) TLS 1.3 | SPKI allowlist + rotation window (sketch) |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.

| `19-tcp-handshake-fsm` | **RFC 9293** TCP | Three-way handshake FSM |
| `20-tcp-teardown-timewait` | **RFC 9293** | FIN/TIME-WAIT |
| `21-tcp-sliding-window` | **RFC 9293** | Send window / ACK advance |
| `22-ip-fragment-reassembly-sketch` | **RFC 791** / **RFC 8200** | Frag offset / caps |
| `23-pmtu-icmp-frag-needed` | **RFC 1191** / **RFC 8201** | PMTUD |
| `24-tcp-options-mss-wscale` | **RFC 9293** / **RFC 7323** | MSS / WS |
| `25-tcp-slow-start-ca` | **RFC 5681** | Slow start vs CA |
