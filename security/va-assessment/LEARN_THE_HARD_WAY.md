# Learn the Hard Way — Vulnerability Assessment (Authorized)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header (ethics first)
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  inventory / policy / finding / CVSS / job logic on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on authorized VA: CVSS / CVE metadata, NIST SP 800-40 / 800-115 assessment concepts,
CIS control mapping at high level, scanner IR (jobs, policies, exports) — never for
building exploits or unauthorized scanning.
