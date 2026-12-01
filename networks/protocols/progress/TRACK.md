# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Protocol mindset
- [ ] 00-01 Length-prefix framing
- [ ] 00-02 State machine sketch

## 01 — HTTP/1.1
- [ ] 01-01 Request line parse
- [ ] 01-02 Response status + headers

## 02 — HTTP/2 frames
- [ ] 02-01 Frame header parse
- [ ] 02-02 SETTINGS payload sketch

## 03 — WebSocket
- [ ] 03-01 Frame header
- [ ] 03-02 Mask / unmask

## 04 — MQTT
- [ ] 04-01 Fixed header
- [ ] 04-02 CONNECT flags

## 05 — SIP
- [ ] 05-01 Start line
- [ ] 05-02 Via header sketch

## 06 — SSH binary packets
- [ ] 06-01 Packet length framing
- [ ] 06-02 MAC length accounting

## 07 — TLS record layer
- [ ] 07-01 Record header
- [ ] 07-02 Content type classify

## 08 — gRPC / protobuf RPC
- [ ] 08-01 Length-prefaced message
- [ ] 08-02 Tag / wire type sketch

## 09 — AMQP
- [ ] 09-01 Frame header
- [ ] 09-02 Method class/id

## 10 — CoAP
- [ ] 10-01 Header parse
- [ ] 10-02 Option delta sketch

## 11 — State machines / timeouts
- [ ] 11-01 Connection FSM
- [ ] 11-02 Idle timeout budget

## 12 — Security / authn (defensive)
- [ ] 12-01 Bearer token shape
- [ ] 12-02 Challenge format sketch

## 13 — XP golden frames
- [ ] 13-01 Golden HTTP request
- [ ] 13-02 Mutate length reject

## 14 — Production partial parse
- [ ] 14-01 Partial frame assemble
- [ ] 14-02 Need-more-data

## 15 — Delivery conformance
- [ ] 15-01 Conformance checklist
- [ ] 15-02 Parse error metrics

## Capstones
- [ ] http-frame-kit
- [ ] mqtt-packet-tool
- [ ] ws-unmask-lab
- [ ] coap-option-walk
- [ ] golden-protocol-suite
- [ ] conformance-gate
