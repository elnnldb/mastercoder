# Hardcore programmer alignment — messaging protocols / SMSC

Not “send SMS from a dashboard.” **Own the messaging core** — store-forward vs
pub/sub vs SMSC, SMPP headers/bind/submit/DLR, MSISDN routing, GSM 03.40 TPDU,
synthetic MAP/USSD, AMQP ack, MQTT QoS gates, XMPP stanzas, HMAC webhooks,
dedup windows, credit windowing, partial PDU reassembly, receipt matrices.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| SMPP PDU header encode/decode | Full SMSC product / carrier peering |
| bind_transmitter / submit_sm / DLR sketches | Live ESME sessions to production SMSC |
| MSISDN longest-prefix route table | Global MNP / number-portability DBs |
| GSM 03.40 SMS-SUBMIT field sketch | Full 7-bit GSM alphabet / concat stack |
| Synthetic USSD MAP invoke/return | Real SS7/SIGTRAN stacks or MAP exploits |
| AMQP routing key + ack; MQTT QoS 0/1 | Full broker clusters / persistence |
| XMPP stanza classify | Full XMPP server / MUC |
| HMAC header sketch + retry | Production KMS / webhook platforms |
| Dedup window + credit window | Distributed idempotency stores |
| Partial PDU need-more-bytes | Zero-copy kernel networking |

## How the pieces fit

```
00 Mindset ──► 01 PDU hdr ──► 02 Bind ──► 03 Submit ──► 04 DLR
        │
        └──── 05 SMSC route ──► 06 TPDU ──► 07 USSD/MAP
                              │
         08 AMQP ──► 09 MQTT ──► 10 XMPP ──► 11 Webhook HMAC
                              │
         12 Dedup ──► 13 Window ──► 14 Partial PDU ──► 15 Receipts
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Placement | 00 | Store-forward vs pub/sub vs SMSC |
| SMPP wire | 01–04 | Header, bind, submit, DLR |
| Telecom path | 05–07 | Route LPM, TPDU, synthetic MAP |
| Buses | 08–10 | AMQP ack, MQTT QoS, XMPP stanza |
| Delivery ops | 11–15 | HMAC, dedup, window, reassembly, receipts |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).

## Ethics

Authorized lab / interop only — **no** spam/SMS-flood attack kits, **no** SS7
exploit PoCs.
