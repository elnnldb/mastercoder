# Learn the Hard Way — API gateway (core)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  match / LB / bucket / breaker on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **gateway core**: RFC 9110 methods/paths, RFC 7519 JWT structure,
OpenAPI as contract edge, OWASP API Security Top 10 high-level map, Envoy/Kong
concepts as industry vocabulary — not product lock-in or exploit kits.
