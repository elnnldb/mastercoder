# 05 — SIP messages

VoIP stacks break when INVITE start-lines and Via branches are mangled: replies take the wrong hop, transactions never match, and calls ring forever or fail one-way. Via is not decoration — it is how responses find their way home.

## Mental model

SIP is text like HTTP: request `METHOD Request-URI SIP/2.0` vs response `SIP/2.0 code reason`. Each hop pushes a Via; the `branch` param correlates the transaction.

## Diagram

```text
  UAC                    Proxy                   UAS
   │                       │                      │
   │  INVITE sip:a@b SIP/2.0                      │
   │  Via: SIP/2.0/UDP uac;branch=z9hG4bK…        │
   │──────────────────────►│─────────────────────►│
   │                       │  Via: …proxy;branch=…│
   │                       │                      │
   │◄──────────────────────│◄─────────────────────│
   │  SIP/2.0 200 OK  (Via stack unwinds)         │

  Request:  METHOD SP Request-URI SP SIP/2.0
  Response: SIP/2.0 SP status-code SP reason
  Via:      SIP/2.0/transport host;branch=…
```

## Labs

- `05-01` — Start line (`lab_05_01_sip_start_line.c`)
- `05-02` — Via header sketch (`lab_05_02_sip_via_header_sketch.c`)

```bash
make lab ID=05-01
```

## Common Mistakes

Parsing responses with the request-line grammar; dropping Via on proxy forward; ignoring `branch=` when matching transactions.

## Checkpoint

1. How do INVITE request and response status lines differ structurally?
2. Why does Via matter for routing replies through proxies?
3. What role does the `branch` parameter play in transaction matching?
4. What fails if a proxy overwrites instead of pushing Via?

## Standards

- **PRIMARY:** RFC 3261 (SIP)
- See also track [REFERENCES.md](../REFERENCES.md)
