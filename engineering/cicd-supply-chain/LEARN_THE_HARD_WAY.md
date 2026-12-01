# Learn the Hard Way — CI/CD & supply chain

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  stages / digests / gates on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **delivery integrity**: SLSA, in-toto, SPDX/CycloneDX, Sigstore concepts,
NIST SSDF — not bypassing production signing or admission controllers.
