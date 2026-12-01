# 03 — Streaming chunk reassembly

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: partial token across chunks — need-more.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (incremental / NeedMore parsers)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  chunk1 "hel" ---+
  chunk2 "lo\"" --+--> buffer / carry --> Token | NeedMore
  chunk3 "..." ---+
```

## Labs

- `lab_03_01_partial_token_need_more` — Partial token need-more
- `lab_03_02_chunk_feed_complete` — Chunk feed complete

```bash
make lab 03-01
# or: cargo test -p m03_streaming_chunk_reassembly --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m03_streaming_chunk_reassembly` or `make lab 03`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Silent truncate instead of reject / NeedMore.
- Copying bytes when a Span would suffice.
- Changing string escape bytes during “normalize.”
- Accepting unknown SQL/JQL constructs instead of fail-closed.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep lossless claims honest (reject > truncate)?
