# 02 — IPv4 / IPv6 headers

Middleboxes and parsers that assume “IP header = 20 bytes” explode on options or IPv6 — checksum offloads, firewalls, and your own length checks disagree, then packets vanish mid-path.

## Mental model

- IPv4: version/IHL nibble, `IHL ≥ 5` → header length in 32-bit words; proto at byte 9; addrs at 12/16.
- IPv6: fixed **40** bytes; payload length excludes the base header; next-header demuxes L4/ext.
- Always bound-check against `n` before trusting length fields.

## Diagram

```text
  IPv4 (min 20 B):
  |Ver|IHL|TOS| TotalLen |  …  |Proto|  …  |   Src    |   Dst    |
  |4b |4b |   |   2 B    |     | 1B  |     |   4 B    |   4 B    |
       └─ words × 4 = hdr bytes

  IPv6 (fixed 40 B):
  |Ver|  …  | PayloadLen | NH | HL |        Src (16)        | Dst (16) |
  |4b |     |    2 B     |1B  |1B  |          16 B          |  16 B    |
```

## Labs

- `lab_02_01_ipv4_header_parse.c` — version/IHL/total/proto/src/dst
- `lab_02_02_ipv6_header_parse.c` — version/next-header/addrs/payload len

```bash
make lab ID=02-01
```

## Explanation

- Reject `ver != 4` / `ihl < 5` and `ver != 6` early.
- IPv4 `total_len` is whole datagram; IPv6 `payload_len` is after the 40-byte base.
- Next-header / protocol values (e.g. 17 = UDP) are the demux key for module 03.

## Common Mistakes

- Treating IHL as bytes instead of words.
- Assuming IPv6 “header length” field exists (it doesn’t on the base header).
- Ignoring `n < hdr` after expanding IHL.

## Checkpoint

1. What does IHL mean, and what is the minimum legal value?
2. Fixed size of the IPv6 base header?
3. Which byte holds IPv4 protocol? IPv6 next-header?
4. How do IPv4 total length and IPv6 payload length differ?
5. Why reject before reading src/dst if `n` is short?

## Standards

- **PRIMARY:** RFC 791 (IPv4); RFC 8200 (IPv6)
- See also track [REFERENCES.md](../REFERENCES.md)
