# 00 — Streaming mindset

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

## Diagram

```text
  bytes on wire
       │
       ▼
  framer / tokenizer
       │
       ▼
  typed values
```

## Labs

- `lab_00_01_incremental_consume` — Incremental byte consume
- `lab_00_02_need_more_data` — NeedMoreData signal

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m00_streaming_mindset` or `make lab 00`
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

- **PRIMARY:** Industry practice (streaming parsers)
- See also track [REFERENCES.md](../REFERENCES.md)
