# 05 — ARP / NDP sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

When L2 resolution fails, every higher protocol looks dead — wrong ARP opcode or a broken Neighbor Solicitation means “host unreachable” with a healthy route table.

## Mental model

- ARP (IPv4): who-has / is-at on the local link; opcode 1 = request, 2 = reply.
- NDP (IPv6): ICMPv6 Neighbor Solicitation (type 135) replaces ARP.
- These labs parse *layouts*, not a full stack or real NIC.

## Diagram

```text
  ARP request (sketch fields):
  | HTYPE | PTYPE | HLEN | PLEN | OPER | SHA | SPA | THA | TPA |
  |  2    |  2    |  1   |  1   |  2   | …  | …  | …  | …  |
                                    ▲
                                 OPER=1 request

  NDP NS (over IPv6 + ICMPv6):
  IPv6 ──► ICMPv6 type=135 ──► target address (+ opts)
```

## Labs

- `lab_05_01_arp_request_parse.c` — parse ARP request fields/opcode
- `lab_05_02_ndp_ns_sketch.c` — recognize ICMPv6 NS sketch

```bash
make lab ID=05-01
```

## Do This

Assert opcode 1 for who-has. For NDP, confirm type 135 on the synthetic fixture — do not assume live RA/NS exchange.

## Common Mistakes

- Treating ARP as routable beyond the link.
- Confusing NDP with ICMPv4.
- Assuming sketch buffers match vendor wire captures byte-for-byte.

## Checkpoint

1. ARP opcode for request? For reply?
2. ICMPv6 type for Neighbor Solicitation?
3. Why can’t ARP resolve an address on another subnet?
4. What does NDP replace for IPv6 on-link discovery?
5. What does the FIDELITY banner imply for Wireshark comparisons?

## Standards

- **PRIMARY:** RFC 826 (ARP); RFC 4861 (NDP)
- See also track [REFERENCES.md](../REFERENCES.md)
