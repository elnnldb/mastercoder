# 00 — Parser mindset

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: lossy vs lossless; reject > truncate; streaming.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (streaming parsers); fail-closed over truncate
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  input bytes / text
       |
       v
  decide: reject | accept exact | need-more
       |
       v
  lossless parse result (no silent truncate)
```

## Labs

- `lab_00_01_lossy_vs_lossless` — Lossy vs lossless
- `lab_00_02_reject_vs_truncate` — Reject vs truncate

```bash
make lab 00-01
# or: cargo test -p m00_parser_mindset --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m00_parser_mindset` or `make lab 00`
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
