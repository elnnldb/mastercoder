# Standards & references — other messaging protocols

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-messaging-ext-mindset` | Email / broker / social / push / financial practice | Placement semantics |
| `01-smtp-command-reply` | **RFC 5321** SMTP | EHLO/MAIL/RCPT/DATA reply codes |
| `02-smtp-dot-stuffing-size-cap` | **RFC 5321** DATA | Dot-stuffing + defensive caps |
| `03-imap-fetch-flags` | **RFC 3501** IMAP | FETCH / FLAGS sketch |
| `04-mime-multipart-boundary` | **RFC 2045** / **RFC 2046** MIME | Boundary + bomb cap |
| `05-stomp-frame` | **STOMP 1.2** | CONNECT/SEND/SUBSCRIBE/ACK |
| `06-nats-pub-sub-protocol` | NATS protocol docs | PUB/SUB/MSG/PING lines |
| `07-kafka-produce-fetch-sketch` | Kafka protocol guide | API key / correlation / topic-partition |
| `08-rcs-mm4-interconnect-sketch` | 3GPP RCS / MM4 concepts | Forward request fields as data |
| `09-fix-tag-value` | FIX Trading Community | SOH-separated tag=value |
| `10-matrix-client-event-sketch` | Matrix client-server | Room event type/body |
| `11-activitypub-inbox-sketch` | ActivityPub W3C | Create/Note addressing |
| `12-irc-message-parse` | **RFC 1459** / **RFC 2812** IRC | prefix/command/params |
| `13-webpush-vapid-envelope-sketch` | **RFC 8030** WebPush / VAPID industry | Envelope fields — no crypto forge |
| `14-jms-destination-mapping` | JMS API concepts | Queue/topic → broker destination |
| `15-partial-frame-reassembly` | Stream framing / need-more-bytes | Multi-protocol reassembly |
| `16-delivery-conformance-matrix` | Interop coverage (industry) | Checklist gate |

Primary anchors:

- **[RFC 5321](https://www.rfc-editor.org/rfc/rfc5321)** — SMTP
- **[RFC 3501](https://www.rfc-editor.org/rfc/rfc3501)** — IMAP
- **[RFC 2045](https://www.rfc-editor.org/rfc/rfc2045)** / **[RFC 2046](https://www.rfc-editor.org/rfc/rfc2046)** — MIME
- **[STOMP 1.2](https://stomp.github.io/stomp-specification-1.2.html)** — text frames
- **[NATS protocol](https://docs.nats.io/reference/reference-protocols/nats-protocol)** — line protocol
- **[Kafka protocol guide](https://kafka.apache.org/protocol)** — request/response wire
- **3GPP RCS / MM4** concepts — MMS interconnect (email-shaped)
- **[FIX Trading Community](https://www.fixtrading.org/)** — tag=value messaging
- **[Matrix client-server](https://spec.matrix.org/)** — room events
- **[ActivityPub](https://www.w3.org/TR/activitypub/)** — W3C federation
- **[RFC 1459](https://www.rfc-editor.org/rfc/rfc1459)** / **[RFC 2812](https://www.rfc-editor.org/rfc/rfc2812)** — IRC
- **[RFC 8030](https://www.rfc-editor.org/rfc/rfc8030)** — WebPush; VAPID industry practice
- **JMS API** concepts — destination abstraction

Ethics: authorized lab / interop only — no spam/flood/injection/broker-abuse kits.

Also see primary SMSC/SMPP track references in [`../messaging/REFERENCES.md`](../messaging/REFERENCES.md).
