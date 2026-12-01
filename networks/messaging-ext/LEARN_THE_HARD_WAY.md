# Learn the Hard Way — other messaging protocols

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  frames / replies / SOH fields / caps on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **messaging interop**: RFC 5321 SMTP, RFC 3501 IMAP, RFC 2045/2046 MIME,
STOMP 1.2, NATS line protocol, Kafka wire sketches, 3GPP RCS/MM4 concepts, FIX
tag=value, Matrix client-server, ActivityPub, RFC 1459/2812 IRC, RFC 8030
WebPush / VAPID envelopes, JMS destination mapping — authorized lab only; not
spam kits, email injection PoCs, or broker abuse recipes.
