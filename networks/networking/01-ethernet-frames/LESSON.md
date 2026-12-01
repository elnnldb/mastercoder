# 01 — Ethernet frames

Switches and NICs drop or misclassify traffic when dst/src/EtherType are wrong — a one-byte swap sends IPv6 into an IPv4 path and “connectivity” vanishes with no useful L3 log.

## Mental model

- Classic header is 14 bytes: 6 dst + 6 src + 2 EtherType (big-endian).
- EtherType selects the next demux (IPv4 / IPv6 / ARP / other).
- Parse fails closed: `n < 14` → reject.

## Diagram

```text
  Offset  0        6        12   14
          |--------|--------|----|
          |  DST   |  SRC   |Type|  payload…
          |  6 B   |  6 B   |2 B |

  EtherType (BE):
    0x0800  IPv4
    0x86DD  IPv6
    0x0806  ARP
```

## Labs

- `lab_01_01_eth_header_parse.c` — extract dst/src/etype from a buffer
- `lab_01_02_ethertype_classify.c` — classify 0x0800 / 0x86DD / 0x0806

```bash
make lab ID=01-01
```

## Do This

Build the 14-byte fixture yourself; assert broadcast dst and IPv4 type. Truncate to 10 bytes and expect failure.

## Common Mistakes

- Reading EtherType little-endian on a host CPU.
- Treating VLAN tags as “always absent” (labs omit 802.1Q — don’t invent it).
- Classifying unknown types as IPv4 by default.

## Checkpoint

1. What is the minimum Ethernet header size without VLAN?
2. EtherType for IPv4? IPv6? ARP?
3. Why is EtherType big-endian on the wire?
4. What should `parse_eth` return when `n < 14`?
5. How does a wrong EtherType present in a packet capture?

## Standards

- **PRIMARY:** IEEE 802.3 (Ethernet)
- See also track [REFERENCES.md](../REFERENCES.md)
