# 11 — Error offset diagnostics

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: line/col from byte offset.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (byte offset → line/col diagnostics)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  text with \n
  byte offset N --> scan --> (line, col) 1-based
```

## Labs

- `lab_11_01_byte_to_line_col` — Byte to line/col
- `lab_11_02_error_with_offset` — Error with offset

```bash
make lab 11-01
# or: cargo test -p m11_error_offset_diagnostics --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m11_error_offset_diagnostics` or `make lab 11`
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
