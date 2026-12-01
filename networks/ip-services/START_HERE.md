# Start here

Goal: **hardcore mastery** of **classic IP services / control-plane protocols** —
ICMP echo structure, DNS headers & QNAME/RDATA, DNSSEC RRSIG *fields as data*,
DHCPv4/v6 TLV, NTP LI/VN/mode/timestamps, BGP OPEN/KEEPALIVE/UPDATE NLRI,
SNMP BER OID sketches, LLDP TLV, light OSPF Hello, validation caps, golden
roundtrips, and RFC conformance gates — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without a live network**. Labs build and parse
**golden bytes**. Defensive only — structure, validation, fail-closed parse.
No amplification / DDoS recipes.

Companion tracks: [`../protocols/`](../protocols/) (HTTP/WS/MQTT/SIP),
[`../networking/`](../networking/) (packets / L2–L4).

## Session 1

```bash
cd mastercoder/networks/ip-services
make lab 00-01
# or: cargo test -p m00_ip_services_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-ip-services-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → ICMP → DNS hdr → Q/A → DNSSEC RRSIG fields
05–09   DHCP → DHCPv6 → NTP → BGP OPEN → BGP NLRI
10–14   SNMP BER → LLDP → OSPF Hello → caps → goldens
15       RFC conformance matrix gate
projects/  proof
```

## Next action

Open `00-ip-services-mindset/src/lab_00_01_control_vs_data_plane.rs`, run `make lab 00-01`, blank and rebuild.
