# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Protocols

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-protocol-mindset` | Industry practice (framing + FSM design) | Length-prefix vs delimiter; see RFCs below |
| `01-http1-request-response` | [RFC 9110](https://datatracker.ietf.org/doc/html/rfc9110) (HTTP Semantics); [RFC 9112](https://datatracker.ietf.org/doc/html/rfc9112) (HTTP/1.1) | Obsoletes RFC 7230–7235 family |
| `02-http2-frames-sketch` | [RFC 9113](https://datatracker.ietf.org/doc/html/rfc9113) (HTTP/2); historically [RFC 7540](https://datatracker.ietf.org/doc/html/rfc7540) | Binary framing / streams |
| `03-websocket-frames` | [RFC 6455](https://datatracker.ietf.org/doc/html/rfc6455) (The WebSocket Protocol) | Opcode, mask, length |
| `04-mqtt-packets` | [OASIS MQTT v5.0](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html); MQTT 3.1.1 OASIS | Not an IETF RFC |
| `05-sip-messages` | [RFC 3261](https://datatracker.ietf.org/doc/html/rfc3261) (SIP) | Start line, Via, dialogs |
| `06-ssh-binary-packets-sketch` | [RFC 4253](https://datatracker.ietf.org/doc/html/rfc4253) (SSH transport) | Binary packet framing; not crypto breaks |
| `07-tls-record-layer` | [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) (TLS 1.3); [RFC 5246](https://datatracker.ietf.org/doc/html/rfc5246) (TLS 1.2) | Record headers / content types |
| `08-grpc-protobuf-rpc-sketch` | [gRPC](https://grpc.io/docs/guides/) over HTTP/2; [Protocol Buffers Encoding](https://protobuf.dev/programming-guides/encoding/); [RFC 9113](https://datatracker.ietf.org/doc/html/rfc9113) | Length-prefaced messages on HTTP/2 |
| `09-amqp-framing-sketch` | [OASIS AMQP 1.0](https://docs.oasis-open.org/amqp/core/v1.0/os/amqp-core-overview-v1.0-os.html); ISO/IEC 19464 | Performatives / frames |
| `10-coap-messages` | [RFC 7252](https://datatracker.ietf.org/doc/html/rfc7252) (CoAP) | Constrained Application Protocol |
| `11-state-machines-timeouts` | Industry practice; SIP timers in [RFC 3261](https://datatracker.ietf.org/doc/html/rfc3261) when relevant | FSM + retransmission budgets |
| `12-security-protocol-authn` | [RFC 4422](https://datatracker.ietf.org/doc/html/rfc4422) (SASL); TLS in [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) | Authn shape, not breaking crypto |
| `13-xp-golden-frames` | Industry practice (golden vectors) | Compare to RFC examples where present |
| `14-production-partial-parse` | Industry practice (streaming parsers) | Partial frames / length budgets |
| `15-delivery-conformance` | Protocol RFCs/OASIS specs above + industry conformance suites | Interop against normative text |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
