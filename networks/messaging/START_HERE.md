# Start here

Goal: **hardcore mastery** of **messaging protocols / SMSC** — store-forward vs
pub/sub vs SMSC, SMPP PDU header/bind/submit/DLR, SMSC MSISDN routing, GSM
03.40 TPDU, synthetic USSD/MAP, AMQP ack, MQTT QoS, XMPP stanzas, HMAC webhook
delivery, dedup windows, credit windowing, partial PDU reassembly, and receipt
conformance — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable PDU builders/parsers**. Specs (SMPP, 3GPP, OASIS,
XMPP) are industry references — labs focus on portable messaging **core**.
**Authorized lab / interop only** — no spam floods, no SS7 attack PoCs.

## Session 1

```bash
cd mastercoder/networks/messaging
make lab 00-01
# or: cargo test -p m00_messaging_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-messaging-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → SMPP header → bind → submit_sm → DLR
05–09   SMSC route → TPDU → USSD/MAP → AMQP → MQTT QoS
10–14   XMPP → webhook HMAC → dedup → window → partial PDU
15       delivery receipt conformance
projects/  proof
```

## Next action

Open `00-messaging-mindset/src/lab_00_01_store_forward_pubsub_smsc.rs`, run `make lab 00-01`, blank and rebuild.
