# Start here

Goal: **hardcore mastery** of **other messaging protocols** — email (SMTP/IMAP/MIME),
brokers (STOMP/NATS/Kafka/JMS), social (Matrix/ActivityPub/IRC), push envelopes
(WebPush/APNs/FCM), financial FIX, RCS/MM4 interconnect sketches, partial frame
reassembly, and a conformance gate — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable PDU/frame builders/parsers**. Companion to
[`../messaging/`](../messaging/) (SMPP/SMSC). Specs are industry references —
labs focus on portable messaging **wire shapes**. **Authorized lab / interop
only** — no spam floods, no email injection exploit PoCs, no broker abuse.

## Session 1

```bash
cd mastercoder/networks/messaging-ext
make lab 00-01
# or: cargo test -p m00_messaging_ext_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-messaging-ext-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → SMTP reply → dot-stuff/caps → IMAP → MIME
05–09   STOMP → NATS → Kafka sketch → MM4 → FIX
10–14   Matrix → ActivityPub → IRC → WebPush → JMS
15–16   partial frames → conformance matrix
projects/  proof
```

## Next action

Open `00-messaging-ext-mindset/src/lab_00_01_family_classify.rs`, run `make lab 00-01`, blank and rebuild.
