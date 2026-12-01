# Learn the Hard Way — Vault / Secrets / HSM / SE (Defensive)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header (ethics first)
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  lease / policy / wrap / session logic on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on the defender/correct-use side: NIST SP 800-57 key management, PKCS#11 mental model, GlobalPlatform SE concepts, Vault-style lease/policy/transit as industry patterns, RFC 7516 JWE high-level, FIPS 140-3 high-level — never for extracting keys or bypassing HSMs.
