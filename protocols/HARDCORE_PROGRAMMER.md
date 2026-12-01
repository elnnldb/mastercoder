# Hardcore Programmer — Become expert at **application-protocol framing** in portable C11:
length-prefix & delimiter framing, HTTP/1.1, HTTP/2 frames, WebSocket, MQTT, SIP, SSH binary
packets (framing/MAC length concepts only), TLS record layer, gRPC length-prefaced messages,
AMQP, CoAP, state machines + timeouts, defensive authn shape checks, golden frames, partial
parse, and conformance delivery — all host-runnable (`make test`).

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models | Framing, FSMs, content types |
| Failure-first | Truncation, bad lengths, need-more |
| Ownership | Explicit byte parses — no live MITM |
| Testability | Golden frames, mutation checks |
| Delivery | Conformance gates + parse error metrics |
| Security | Defensive authn validation only |

## Non-goals

- Credential attacks / password cracking
- Breaking TLS/SSH crypto or forging MACs
- Live unauthorized capture of others' traffic
- Full production protocol stacks
