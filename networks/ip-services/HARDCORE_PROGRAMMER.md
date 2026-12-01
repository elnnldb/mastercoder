# Hardcore programmer alignment — IP services (classic protocols)

Not “run dig/nmap and call it done.” **Own the wire formats** — ICMP type/code/
checksum sketches, DNS ID/flags/counts, QNAME compression pointers, A/AAAA
RDATA, RRSIG *field layout* (no crypto forge), DHCP/DHCPv6 TLV, NTP
LI/VN/mode/timestamps, BGP marker/len/type + NLRI prefix encode, SNMP BER
OID light, LLDP TLV, OSPF Hello light, validation caps, golden roundtrips.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Host golden encode/decode | Live network probing / scanning |
| DNS header + QNAME/RDATA | Full recursive resolver / cache poisoning kits |
| RRSIG fields as data | Signature forge / crypto attacks |
| DHCP/DHCPv6 TLV parse | Rogue DHCP / amplification attack PoCs |
| NTP timestamps / skew check | NTP amplification / DDoS recipes |
| BGP OPEN/KEEPALIVE + NLRI sketch | Route hijack labs / live peering |
| SNMP BER OID / GET sketch | Community-string brute / write exploits |
| Caps on counts/lengths | Fuzz-to-crash weaponization |

## How the pieces fit

```
00 Mindset ──► 01 ICMP ──► 02 DNS hdr ──► 03 Q/A ──► 04 RRSIG fields
        │
        └──── 05 DHCP ──► 06 DHCPv6 ──► 07 NTP ──► 08 BGP OPEN ──► 09 NLRI
                              │
         10 SNMP ──► 11 LLDP ──► 12 OSPF ──► 13 Caps ──► 14 Goldens ──► 15 Gate
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Placement | 00 | Control-plane vs data-plane; fail-closed |
| Echo / health | 01 | Type/code + checksum sketch |
| Name / addr | 02–04 | Header, QNAME, RDATA, RRSIG fields |
| Host config | 05–06 | DHCPv4/v6 TLV structure |
| Time | 07 | LI/VN/mode + timestamps |
| Routing CP | 08–09, 12 | BGP + light OSPF |
| Mgmt / discovery | 10–11 | SNMP BER, LLDP TLV |
| Hardening | 13–15 | Caps, roundtrip, RFC gate |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
