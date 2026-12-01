# Hardcore Programmer — Become expert at **packet layouts, routing, and defensive analysis** in portable C11: Ethernet → IP → UDP/TCP → DNS/TLS framing, LPM, NAT/ACL sketches, self-made PCAP, filter predicates, congestion sims, ECMP, golden packets, partial-failure, spoof detection, and observability — all host-runnable (`make test`). alignment map

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Layers, headers, LPM, NAT 5-tuples |
| Failure-first | Truncation, bad lengths, ACL deny, RTO |
| Ownership | Explicit byte parses — no live capture of others |
| Testability | Golden packets, mutation checks |
| Delivery | Counters + span IDs |
| Security | Spoof/TTL/MAC-IP *detection* only |

## Non-goals

- Live unauthorized packet capture of others' traffic
- Attack tooling / exploitation
- Full kernel BPF verifier or production TCP stack
