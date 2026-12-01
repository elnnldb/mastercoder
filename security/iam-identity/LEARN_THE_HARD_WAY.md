# Learn the Hard Way — IAM / Identity (Defensive)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header (ethics first)
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  principal / claim / scope / posture logic on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on the defender side: RFC 6749 OAuth, RFC 7519 JWT, OpenID Connect Core,
W3C WebAuthn / FIDO2, SAML 2.0, SCIM 2.0, NIST SP 800-63 (IAL/AAL/FAL) —
never for credential stuffing, token theft, KYC fraud, or MFA bypass.
