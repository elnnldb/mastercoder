# 01 — Byte span zero-copy

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: Span {start,end} over &str/&[u8].

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (zero-copy views / rope spans)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  owned buffer: "SELECT id FROM t"
                 ^0              ^len
       |
       v
  Span{start,end} --> &str / &[u8] view (no copy)
```

## Labs

- `lab_01_01_span_over_str` — Span over &str
- `lab_01_02_span_slice_u8` — Span over &[u8]

```bash
make lab 01-01
# or: cargo test -p m01_byte_span_zero_copy --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m01_byte_span_zero_copy` or `make lab 01`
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
