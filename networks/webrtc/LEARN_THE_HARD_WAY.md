# Learn the Hard Way — WebRTC

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  SDP / ICE / RTP fields on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **defensive/interop WebRTC**: RFC 8829 JSEP, RFC 8445 ICE, RFC 3550 RTP,
RFC 3711 SRTP concepts, WebRTC W3C — not crypto forge or call abuse.
