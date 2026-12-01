# Learn the Hard Way — Fast query parsers

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  spans / tokens / AST / caps on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **lossless parsing craft**: RFC 4180 CSV, RFC 8259 / RFC 6901 JSON,
SQL grammar concepts, Jira JQL vocabulary, PEG/recursive-descent practice,
Unicode TR#31 idents (light) — not full database engines or nightly-only SIMD.
