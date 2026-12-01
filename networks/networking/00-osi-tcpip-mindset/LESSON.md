# 00 — OSI / TCP-IP mindset

Prod outages get blamed on “the network” until someone names the plane that owns the broken field — wrong layer → wrong tool, wrong ticket, wrong night.

## Mental model

- OSI names *roles*; TCP/IP is the stack you ship.
- Each layer wraps the upper PDU; lengths nest or the frame is nonsense.
- DNS/TLS live at the application plane even when they ride UDP/TCP.

## Diagram

```text
  App     DNS / TLS / HTTP          ◄── names, certs, verbs
  Trans   UDP / TCP                 ◄── ports, reliability
  Net     IPv4 / IPv6 / ICMP        ◄── addresses, TTL
  Link    Ethernet / ARP            ◄── MAC, EtherType
  Phys    wire / radio              ◄── bits

  Encapsulation (on wire):
  [ Eth | IP | L4 | payload ]
        └──────────┬─────────┘
              nest lengths here
```

## Labs

- `lab_00_01_layer_map.c` — map ethernet/ip/udp/tcp/dns to layers
- `lab_00_02_encapsulation_sketch.c` — total frame size from nested headers

```bash
make lab ID=00-01
```

## Do This

Implement both labs green. Trace one DNS-over-UDP query mentally through every header. Then wipe bodies and re-blind in 48h.

## Common Mistakes

- Calling DNS “layer 4” because it uses UDP.
- Forgetting ARP is link-local while ICMP is network.
- Adding header sizes without checking payload nesting.

## Checkpoint

1. Which plane owns DNS vs TCP vs Ethernet?
2. Why must eth + ip + l4 + payload lengths nest?
3. Where does ARP sit relative to IPv4?
4. What breaks first if you debug L7 with only L3 tools?
5. Give one prod symptom that looks “network” but is really app framing.

## Standards

- **PRIMARY:** ISO/IEC 7498-1 (OSI); RFC 1122 (Internet host requirements)
- See also track [REFERENCES.md](../REFERENCES.md)
