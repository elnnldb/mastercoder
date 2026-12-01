# Messaging — hardcore **messaging protocols / SMSC** (Rust)

Become expert at **telecom messaging & message buses** in Rust: store-and-forward
vs pub/sub vs SMSC, SMPP PDU header/bind/submit/deliver-sm receipts, SMSC
MSISDN routing, GSM 03.40 SMS-SUBMIT TPDU sketches, synthetic USSD/MAP invoke,
AMQP publish/consume+ack, MQTT QoS 0/1 gates, XMPP stanzas, HMAC-signed webhook
delivery + retry, idempotent dedup windows, SMPP credit windowing, partial PDU
reassembly, and delivery receipt conformance — all **host-testable PDU
builders/parsers**.

> SMPP / 3GPP / OASIS / XMPP specs are industry references — labs are portable
> **interop sketches**, not product SMSC lock-in. **Authorized lab only** —
> no spam/SMS-flood kits, no SS7 exploit PoCs.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networks/messaging
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Messaging mindset](./00-messaging-mindset/) | Store-forward vs pub/sub vs SMSC |
| 01 | [SMPP PDU header](./01-smpp-pdu-header/) | command_length/id/status/seq |
| 02 | [SMPP bind transmit](./02-smpp-bind-transmit/) | bind_transmitter fields |
| 03 | [SMPP submit_sm](./03-smpp-submit-sm/) | destination / short_message |
| 04 | [SMPP deliver_sm DLR](./04-smpp-deliver-sm-receipt/) | DLR receipt fields |
| 05 | [SMSC routing](./05-smsc-routing-sketch/) | MSISDN → route table |
| 06 | [GSM 03.40 TPDU](./06-gsm-03.40-tpdu-sketch/) | SMS-SUBMIT TPDU fields |
| 07 | [USSD MAP sketch](./07-ussd-map-sketch/) | Synthetic invoke/return |
| 08 | [AMQP pub/consume](./08-amqp-basic-publish-consume/) | Routing key + ack |
| 09 | [MQTT QoS](./09-mqtt-pub-sub-qos/) | QoS 0/1 gate |
| 10 | [XMPP stanza](./10-xmpp-stanza-sketch/) | message/presence/iq |
| 11 | [Webhook signed](./11-webhook-signed-delivery/) | HMAC header + retry |
| 12 | [Idempotency dedup](./12-idempotency-dedup/) | message-id dedup window |
| 13 | [Throttle window](./13-throttle-credit-window/) | SMPP windowing / rate |
| 14 | [Partial PDU](./14-partial-pdu-reassembly/) | need-more-bytes |
| 15 | [Receipt conformance](./15-delivery-conformance-receipts/) | Receipt status matrix |

## Rules

- Rust only; domain track policy.
- Host tests only — PDU builders/parsers, no live spam/flood.
- Real algorithms in labs (encode/decode, route LPM, QoS gates, windowing).
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive/interop focus — authorized lab only; no SS7 exploit kits.
