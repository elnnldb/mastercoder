# 01 — Framing / length-prefix

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

## Diagram

```text
  bytes
    │ framing (len / delim)
    ▼
  tokens / fields
    │ schema / types
    ▼
  values  (reject on truncate / overflow)
```

## Labs

- `lab_01_01_u32be_frame` — u32 BE length-prefix frame
- `lab_01_02_split_frames` — Split stream into frames

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m01_framing_length_prefix` or `make lab 01`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Treating truncation as a hard error (or vice versa).
- Allocating from attacker-controlled lengths without caps.
- Skipping golden vectors after a “quick refactor.”

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- **PRIMARY:** Industry practice; length fields appear in many RFCs (e.g. TLS RFC 8446)
- See also track [REFERENCES.md](../REFERENCES.md)
