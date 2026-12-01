# Learn the Hard Way — messaging protocols / SMSC

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  PDU bytes / route table / QoS / window on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **messaging interop**: SMPP 3.4/5.0 PDU shapes, 3GPP TS 23.040 / GSM
03.40 TPDU fields, OASIS AMQP & MQTT semantics, XMPP RFC 6120/6121 stanzas,
RFC 2104 HMAC for signed webhooks — authorized lab only; not spam kits or
SS7 exploit PoCs.
