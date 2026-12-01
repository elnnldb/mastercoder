# 04 — JSON Pointer extract lossless

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: path extract without rewriting rest.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** **RFC 6901** JSON Pointer; **RFC 8259** JSON
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  doc bytes + pointer "/a/0/b"
       |
       v
  walk keys/indices (RFC 6901 sketch)
       |
       v
  Span of matched value (rest untouched)
```

## Labs

- `lab_04_01_pointer_path_parse` — Pointer path parse
- `lab_04_02_extract_without_rewrite` — Extract without rewrite

```bash
make lab 04-01
# or: cargo test -p m04_json_pointer_extract_lossless --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m04_json_pointer_extract_lossless` or `make lab 04`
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
