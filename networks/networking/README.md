# Networking Master — hardcore track

Become expert at **packet layouts, routing, and defensive analysis** in portable C11: Ethernet → IP → UDP/TCP → DNS/TLS framing, LPM, NAT/ACL sketches, self-made PCAP, filter predicates, congestion sims, ECMP, golden packets, partial-failure, spoof detection, and observability — all host-runnable (`make test`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networking
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [OSI/TCP-IP](./00-osi-tcpip-mindset/) | Layers + encaps |
| 01 | [Ethernet](./01-ethernet-frames/) | MAC + EtherType |
| 02 | [IPv4/IPv6](./02-ipv4-ipv6-headers/) | Header parse |
| 03 | [UDP/TCP](./03-udp-tcp-segments/) | Ports/flags/seq |
| 04 | [Routing/LPM](./04-routing-tables-longest-prefix/) | Longest prefix |
| 05 | [ARP/NDP](./05-arp-ndp-sketch/) | Neighbor sketches |
| 06 | [NAT/ACL](./06-nat-firewall-acl-sketch/) | ACL + SNAT map |
| 07 | [DNS](./07-dns-message-parse/) | Hdr + QNAME |
| 08 | [TLS framing](./08-tls-record-framing-sketch/) | Record headers |
| 09 | [PCAP lite](./09-pcap-lite/) | Write+parse self packets |
| 10 | [Filter sketch](./10-bpf-filter-sketch/) | Predicate compile |
| 11 | [Congestion](./11-congestion-retransmit-sim/) | RTO + AIMD |
| 12 | [ECMP/LB](./12-load-balancing-ecmp-sketch/) | Hash + WRR |
| 13 | [XP goldens](./13-xp-golden-packets/) | Tables + mutate |
| 14 | [Partial fail](./14-production-partial-fail/) | Assemble + budget |
| 15 | [Spoof detect](./15-security-spoof-detect/) | Defensive checks |
| 16 | [Observability](./16-delivery-observability/) | Metrics + spans |
| 17 | [TLS pin rotation](./17-tls-pin-rotation-drill/) | SPKI allowlist + rotate window |

## Rules

- Packet labs use **self-generated** buffers / tiny pcap writers — not live unauthorized capture.
- TLS labs are **header/framing parse only** — no crypto breaks.
- Security module is defensive detection, not offense.
