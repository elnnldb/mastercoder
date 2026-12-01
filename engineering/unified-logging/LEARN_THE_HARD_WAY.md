# Learn the Hard Way — unified format logging

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  schema / redact / route / metrics on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **unified logging contracts**: OpenTelemetry Logs, ECS field concepts,
RFC 5424 severity vocabulary, W3C Trace Context, JSON RFC 8259, OWASP logging
cheat sheet (high-level) — not SIEM product lock-in or secret exfil recipes.
