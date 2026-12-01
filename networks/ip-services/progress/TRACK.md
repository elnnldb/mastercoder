# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — ip services mindset
- [ ] 00-01 Control-plane vs data-plane
- [ ] 00-02 Fail-closed parse

## 01 — icmp echo parse
- [ ] 01-01 Type/code parse
- [ ] 01-02 Checksum sketch

## 02 — dns message header
- [ ] 02-01 ID and flags
- [ ] 02-02 QDCOUNT / ANCOUNT

## 03 — dns question answer
- [ ] 03-01 QNAME compress sketch
- [ ] 03-02 A / AAAA RDATA

## 04 — dnssec rrsig sketch
- [ ] 04-01 RRSIG fields
- [ ] 04-02 Type covered + algorithm

## 05 — dhcp discover offer
- [ ] 05-01 op / htype / xid
- [ ] 05-02 Options TLV

## 06 — dhcpv6 solicit advertise sketch
- [ ] 06-01 Msg-type + transaction-id
- [ ] 06-02 Option TLV sketch

## 07 — ntp packet
- [ ] 07-01 LI / VN / mode
- [ ] 07-02 Timestamps

## 08 — bgp open keepalive sketch
- [ ] 08-01 Marker / length / type
- [ ] 08-02 OPEN + KEEPALIVE

## 09 — bgp update nlri sketch
- [ ] 09-01 Prefix encode
- [ ] 09-02 NLRI parse sketch

## 10 — snmp ber get sketch
- [ ] 10-01 OID TLV sketch
- [ ] 10-02 BER GET PDU sketch

## 11 — lldp tlv sketch
- [ ] 11-01 TLV header
- [ ] 11-02 Chassis / Port ID

## 12 — ospf hello sketch
- [ ] 12-01 OSPF header
- [ ] 12-02 Hello fields

## 13 — validation caps bombs
- [ ] 13-01 Max QDCOUNT cap
- [ ] 13-02 Option length caps

## 14 — goldens roundtrip
- [ ] 14-01 ICMP/DNS roundtrip
- [ ] 14-02 NTP/DHCP roundtrip

## 15 — delivery conformance matrix
- [ ] 15-01 RFC coverage checklist
- [ ] 15-02 Conformance gate
