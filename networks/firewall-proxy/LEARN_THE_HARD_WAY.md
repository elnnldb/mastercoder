# Learn the Hard Way — Firewall + Proxy (Defensive)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header (ethics first)
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  ACL / state / proxy routing on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on the defender/ops side: RFC 791/8200/793/1918, RFC 7230/9110, NIST SP 800-41,
PCI segmentation concepts (high-level), vendor-neutral appliance catalogs —
never for building bypasses.
