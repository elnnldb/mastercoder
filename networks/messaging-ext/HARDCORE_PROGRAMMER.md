# Hardcore programmer alignment — other messaging protocols

Not “send mail from a dashboard.” **Own the other messaging core** — email
command/reply + caps, IMAP/MIME, STOMP/NATS/Kafka wire sketches, RCS/MM4
interconnect fields, FIX SOH tags, Matrix/ActivityPub/IRC, push envelopes,
JMS destination mapping, partial reassembly, conformance gates.

Companion: primary SMSC/SMPP track is [`../messaging/`](../messaging/).

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| SMTP reply codes + session order | Full MTA product / open relays |
| Dot-stuffing + size/line caps | Email injection exploit PoCs |
| IMAP FETCH/FLAGS sketch | Full IMAP server / IDLE stacks |
| MIME boundary + part bomb caps | Full MIME codec / virus scanners |
| STOMP/NATS frames & lines | Broker clusters / persistence abuse |
| Kafka header + topic-partition sketch | Full Kafka broker / produce floods |
| MM4 forward fields as data | Live RCS carrier interconnect |
| FIX tag=value parse/validate | Algo trading / market abuse |
| Matrix/ActivityPub/IRC field sketches | Full homeserver / federation spam |
| WebPush/APNs/FCM envelope fields | Crypto forge / credential theft |
| JMS → broker destination map | Full JMS provider |
| Partial frame reassembly + gate | Zero-copy kernel networking |

## How the pieces fit

```
00 Mindset ──► 01 SMTP reply ──► 02 Caps ──► 03 IMAP ──► 04 MIME
        │
        └──── 05 STOMP ──► 06 NATS ──► 07 Kafka ──► 08 MM4 ──► 09 FIX
                              │
         10 Matrix ──► 11 AP ──► 12 IRC ──► 13 Push ──► 14 JMS
                              │
         15 Partial frames ──► 16 Conformance gate
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Placement | 00 | Email/broker/social/push/financial |
| Email wire | 01–04 | SMTP, caps, IMAP, MIME |
| Brokers | 05–07, 14 | STOMP, NATS, Kafka, JMS map |
| Interconnect / finance | 08–09 | MM4 fields, FIX SOH |
| Social / push | 10–13 | Matrix, AP, IRC, envelopes |
| Delivery ops | 15–16 | Reassembly, conformance |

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

Authorized lab / interop only — **no** spam/flood kits, **no** email injection
exploit PoCs, **no** broker abuse recipes.
