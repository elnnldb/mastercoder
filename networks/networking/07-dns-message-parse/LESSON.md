# 07 — DNS message parse

Bad QNAME parsing or a wrong header ID/flag mishandles responses — clients retry into storms, caches poison nothing useful, and “DNS is down” is really your length/label decoder.

## Mental model

- DNS header is **12 bytes**: ID, flags, QD/AN/NS/AR counts.
- QNAME: length-prefixed labels ending in `0` (`3www7example3com0`).
- Compression pointers exist on the wire; these labs focus on header + simple QNAME.

## Diagram

```text
  Header (12 B):
  |  ID  | flags | QDCOUNT | ANCOUNT | NSCOUNT | ARCOUNT |
  | 2 B  |  2 B  |   2 B    |   2 B   |   2 B   |   2 B   |

  QNAME:
  [3]|w|w|w|[7]|e|x|a|m|p|l|e|[3]|c|o|m|[0]
   ▲ label lens                         ▲ root
```

## Labs

- `lab_07_01_dns_header.c` — parse 12-byte DNS header fields
- `lab_07_02_dns_qname.c` — decode length-prefixed labels to a name

```bash
make lab ID=07-01
```

## Do This

Assert ID/flags/counts from a fixture. Walk QNAME labels until zero; reject overlong or truncated names.

## Common Mistakes

- Assuming names are C strings on the wire.
- Ignoring that counts are big-endian.
- Accepting a label length that walks past the buffer end.

## Checkpoint

1. DNS header size?
2. How are labels encoded (not dotted ASCII)?
3. What terminates a QNAME?
4. Which header fields are QDCOUNT / ANCOUNT?
5. What happens if a label length claims more bytes than remain?

## Standards

- **PRIMARY:** RFC 1035 (DNS)
- See also track [REFERENCES.md](../REFERENCES.md)
