# Learn the Hard Way — Schema Codegen Master

This track is **not** empty TODO stubs. Every lab is a complete annotated example.

## The loop

```
1. READ   LESSON.md + lab WHY header
2. RUN    cargo test / make lab → GREEN
3. TRACE  schema → AST → IR → emit on paper
4. BLANK  delete bodies (keep tests)
5. BUILD  re-implement until green
6. TEACH  explain aloud; check TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

## Expert bar

- Green twice (reference + rebuild)
- Explain why IR sits between schema AST and target emit
- Name when DER vs COER vs PER changes generated codecs
- Capstones use your emitters
- Never confuse “protoc works” with “I can own a compiler pipeline”
