# 03 — UDP / TCP segments

Handshake and load-balancer bugs often hide in flags/seq — you “open” a socket that never completes SYN-ACK, or a health check hashes UDP ports wrong because length was truncated.

## Mental model

- UDP = 8 fixed bytes: sport, dport, length (≥ 8), checksum.
- TCP min header = 20 bytes; data offset (words) ≥ 5; flags in byte 13.
- SYN=0x02, ACK=0x10, FIN=0x01, RST=0x04 — combine for state machines.

## Diagram

```text
  UDP (8 B):
  | sport | dport |  len  | csum  |
  |  2 B  |  2 B  |  2 B  |  2 B  |

  TCP (≥ 20 B):
  | sport | dport |     seq     |     ack     |off|flags| … |
  |  2 B  |  2 B  |     4 B     |     4 B     |4b | 1B  |

  flags byte:  … | ACK | PSH | RST | SYN | FIN
                   0x10        0x04  0x02  0x01
```

## Labs

- `lab_03_01_udp_header_parse.c` — sport/dport/len with BE reads
- `lab_03_02_tcp_flags_seq.c` — seq/ack + SYN/ACK bits + data_off

```bash
make lab ID=03-01
```

## Do This

Parse the UDP fixture (sport 5060 → DNS 53). For TCP, assert SYN+ACK and reject `data_off < 5`.

## Common Mistakes

- Accepting UDP `len < 8`.
- Reading TCP flags from the wrong offset (byte 12 is data_off/reserved).
- Confusing host-order ports with wire BE.

## Checkpoint

1. UDP header size? Minimum legal UDP length field?
2. Which bit masks are SYN and ACK?
3. Where is the TCP sequence number in the header?
4. What does data offset measure (bits vs words)?
5. Why can a “valid” UDP length still be truncated on the wire?

## Standards

- **PRIMARY:** RFC 768 (UDP); RFC 9293 (TCP, updates RFC 793)
- See also track [REFERENCES.md](../REFERENCES.md)
