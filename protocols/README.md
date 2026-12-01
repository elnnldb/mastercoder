# Protocols Master — hardcore application-layer track

Become expert at **application-protocol framing and parsers** in portable C11:
length-prefix & delimiter framing, HTTP/1.1 request/response, HTTP/2 frames,
WebSocket masking, MQTT fixed headers, SIP start lines, SSH binary packet
*framing* (not crypto breaks), TLS record headers, gRPC length-prefaced RPC,
AMQP frames, CoAP options, connection FSMs + timeouts, defensive authn shape
checks, golden frames, partial parse, and conformance delivery — all
host-runnable (`make test`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/protocols
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Protocol mindset](./00-protocol-mindset/) | Framing + FSM sketch |
| 01 | [HTTP/1.1](./01-http1-request-response/) | Request + status |
| 02 | [HTTP/2 frames](./02-http2-frames-sketch/) | Frame hdr + SETTINGS |
| 03 | [WebSocket](./03-websocket-frames/) | Header + unmask |
| 04 | [MQTT](./04-mqtt-packets/) | Fixed hdr + CONNECT |
| 05 | [SIP](./05-sip-messages/) | Start line + Via |
| 06 | [SSH packets](./06-ssh-binary-packets-sketch/) | Length + MAC sizing |
| 07 | [TLS records](./07-tls-record-layer/) | Record hdr + types |
| 08 | [gRPC/protobuf](./08-grpc-protobuf-rpc-sketch/) | Length-prefaced RPC |
| 09 | [AMQP](./09-amqp-framing-sketch/) | Frame hdr + method |
| 10 | [CoAP](./10-coap-messages/) | Header + options |
| 11 | [FSM / timeouts](./11-state-machines-timeouts/) | States + idle budget |
| 12 | [Authn defensive](./12-security-protocol-authn/) | Token/challenge shape |
| 13 | [XP goldens](./13-xp-golden-frames/) | Tables + mutate |
| 14 | [Partial parse](./14-production-partial-parse/) | Assemble + need-more |
| 15 | [Delivery](./15-delivery-conformance/) | Conformance + metrics |

## Rules

- Labs use **self-generated** buffers — not live unauthorized capture.
- SSH/TLS modules are **framing / length concepts only** — no crypto breaks.
- Security module is defensive validation, not credential attacks.
