# Learn the Hard Way — PKI + V2X PKI (Defensive)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header (ethics first)
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  chain / CRL / OCSP / V2X role logic on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on the defender side: RFC 5280 path validation, RFC 6960 OCSP, RFC 6962 CT, NIST SP 800-57, IEEE 1609.2, ETSI TS 103 097 / 102 941, CAMP/SCMS concepts — never for forging certs, compromising CAs, or attacking V2X privacy.
