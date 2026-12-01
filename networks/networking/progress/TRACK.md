# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — OSI / TCP-IP mindset
- [ ] 00-01 Layer map
- [ ] 00-02 Encapsulation sketch

## 01 — Ethernet frames
- [ ] 01-01 Eth header parse
- [ ] 01-02 EtherType classify

## 02 — IPv4 / IPv6 headers
- [ ] 02-01 IPv4 header parse
- [ ] 02-02 IPv6 header parse

## 03 — UDP / TCP segments
- [ ] 03-01 UDP header parse
- [ ] 03-02 TCP flags + seq

## 04 — Routing / LPM
- [ ] 04-01 LPM match
- [ ] 04-02 Route insert by prefix

## 05 — ARP / NDP sketch
- [ ] 05-01 ARP request parse
- [ ] 05-02 NDP NS sketch

## 06 — NAT / firewall ACL
- [ ] 06-01 ACL match
- [ ] 06-02 NAT port map

## 07 — DNS message parse
- [ ] 07-01 DNS header
- [ ] 07-02 DNS QNAME

## 08 — TLS record framing
- [ ] 08-01 TLS record header
- [ ] 08-02 TLS handshake type

## 09 — PCAP lite
- [ ] 09-01 PCAP write header
- [ ] 09-02 PCAP parse record

## 10 — BPF filter sketch
- [ ] 10-01 Predicate compile
- [ ] 10-02 Filter run on buffer

## 11 — Congestion / retransmit
- [ ] 11-01 Timeout retransmit
- [ ] 11-02 AIMD cwnd

## 12 — ECMP / LB
- [ ] 12-01 ECMP hash
- [ ] 12-02 Weighted round-robin

## 13 — XP golden packets
- [ ] 13-01 Golden UDP frame
- [ ] 13-02 Mutate length check

## 14 — Production partial fail
- [ ] 14-01 Partial read assemble
- [ ] 14-02 Retry budget

## 15 — Security spoof detect
- [ ] 15-01 TTL anomaly
- [ ] 15-02 MAC-IP bind check

## 16 — Delivery observability
- [ ] 16-01 Metric counters
- [ ] 16-02 Trace span id

## 17 — TLS pin rotation drill
- [ ] 17-01 Pin set validate (SPKI sha256)
- [ ] 17-02 Rotation window old+new

- [ ] mini-pcap-toolkit
- [ ] lpm-router
- [ ] dns-qname-tool
- [ ] acl-nat-box
- [ ] spoof-guard
- [ ] obs-counters
