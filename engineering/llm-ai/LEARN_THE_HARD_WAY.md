# Learn the Hard Way — LLM / AI engineering

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  tokens / schema / rank / gates on paper
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **engineering around LLMs**: OpenAI/Anthropic message concepts, JSON
Schema, OpenTelemetry GenAI semantic conventions, OWASP LLM Top 10 (defensive
map), NIST AI RMF (high-level) — not GPU training, jailbreak cookbooks, or
product lock-in.
