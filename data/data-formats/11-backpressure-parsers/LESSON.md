# 11 — Backpressure parsers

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

- `lab_11_01_buffer_limit` — Parser buffer limit
- `lab_11_02_pause_resume` — Pause when full / resume

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m11_backpressure_parsers` or `make lab 11`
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

- **PRIMARY:** Industry practice (backpressured parsers)
- See also track [REFERENCES.md](../REFERENCES.md)
