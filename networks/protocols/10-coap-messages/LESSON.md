# 10 — CoAP messages

Constrained IoT devices speak CoAP over UDP; a wrong version/TKL or broken option-delta chain drops GETs or opens amplification paths. Options are delta-encoded — absolute option numbers are never on the wire as-is.

## Mental model

4-byte header: Ver|T|TKL, Code, Message ID, then token, then options (delta + length), then optional payload marker `0xFF`.

## Diagram

```text
  Client (IoT)                        Server
    │                                    │
    │  CON GET mid=0x1234 Uri-Path…      │
    │───────────────────────────────────►│
    │  ACK / 2.05 Content                │
    │◄───────────────────────────────────│

  Header (4 octets):
  | Ver(2) T(2) TKL(4) | Code(8) | Message ID(16) | Token[TKL] |

  Options (delta-encoded):
  prev=0
    Uri-Path (11): delta=11 → option 11
    Uri-Path again: delta=0  → option 11 again
  | delta | len | value… |  (13/14 = extended)
```

## Labs

- `10-01` — Header parse (`lab_10_01_coap_header_parse.c`)
- `10-02` — Option delta (`lab_10_02_coap_option_delta.c`)

```bash
make lab ID=10-01
```

## Common Mistakes

Accepting Ver≠1; treating option delta as absolute number; forgetting consecutive same options use delta 0.

## Checkpoint

1. What is the CoAP version field value you should accept?
2. How do option deltas compress successive option numbers?
3. What do T (type) and TKL control in the first byte?
4. Why must Message ID be preserved for CON/ACK matching?

## Standards

- **PRIMARY:** RFC 7252 (CoAP)
- See also track [REFERENCES.md](../REFERENCES.md)
