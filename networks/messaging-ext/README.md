# Messaging-ext — hardcore **other messaging protocols** (Rust)

Companion to [`../messaging/`](../messaging/) (SMPP/SMSC/AMQP/MQTT/XMPP). This track
covers protocols **not** deeply covered there: SMTP/IMAP/MIME, STOMP, NATS, Kafka
wire (produce/fetch sketch), RCS/MM4 interconnect, FIX tag=value, Matrix/ActivityPub
light, IRC, WebPush/APNs/FCM *envelope* sketches, JMS destination mapping, partial
frame reassembly, and a delivery conformance matrix — all **host-testable**
parsers/builders with fail-closed size caps.

> Cross-links: primary SMSC/SMPP track is [`../messaging/`](../messaging/); app-layer
> HTTP/WS/SIP in [`../protocols/`](../protocols/); Kafka is also touched in data-systems —
> here the focus is **messaging wire shapes**. Specs are industry references —
> **authorized lab / interop only**. No spam/flood kits, no email injection exploit
> PoCs, no broker abuse recipes.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networks/messaging-ext
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Messaging-ext mindset](./00-messaging-ext-mindset/) | Email vs broker vs social vs push vs financial |
| 01 | [SMTP command/reply](./01-smtp-command-reply/) | EHLO/MAIL/RCPT/DATA reply codes |
| 02 | [SMTP dot-stuffing / caps](./02-smtp-dot-stuffing-size-cap/) | Message size / line caps |
| 03 | [IMAP FETCH/FLAGS](./03-imap-fetch-flags/) | FETCH / FLAGS sketch |
| 04 | [MIME multipart](./04-mime-multipart-boundary/) | Boundary parse + bomb cap |
| 05 | [STOMP frame](./05-stomp-frame/) | CONNECT/SEND/SUBSCRIBE/ACK |
| 06 | [NATS pub/sub](./06-nats-pub-sub-protocol/) | PUB/SUB/MSG/PING lines |
| 07 | [Kafka produce/fetch](./07-kafka-produce-fetch-sketch/) | API key / correlation / topic-partition |
| 08 | [RCS/MM4 interconnect](./08-rcs-mm4-interconnect-sketch/) | MM4 forward fields as data |
| 09 | [FIX tag=value](./09-fix-tag-value/) | SOH-separated 8=FIX.4.2\|35=D\|… |
| 10 | [Matrix event](./10-matrix-client-event-sketch/) | Room event type/body |
| 11 | [ActivityPub inbox](./11-activitypub-inbox-sketch/) | Create/Note addressing |
| 12 | [IRC message](./12-irc-message-parse/) | prefix/command/params |
| 13 | [WebPush/VAPID envelope](./13-webpush-vapid-envelope-sketch/) | Auth + endpoint (no crypto forge) |
| 14 | [JMS destination map](./14-jms-destination-mapping/) | Queue/topic → broker dest |
| 15 | [Partial frame reassembly](./15-partial-frame-reassembly/) | need-more-bytes |
| 16 | [Delivery conformance](./16-delivery-conformance-matrix/) | Coverage checklist gate |

## Rules

- Rust only; domain track policy.
- Host tests only — PDU/frame builders/parsers, no live spam/flood.
- Real algorithms in labs (encode/decode, state gates, size caps, framing).
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive/interop focus — authorized lab only; no injection/broker-abuse kits.
