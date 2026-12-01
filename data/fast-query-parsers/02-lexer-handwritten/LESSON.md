# 02 — Handwritten lexer

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: idents/ops/strings with escape exactness.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Unicode TR#31 idents (light); recursive-descent / hand lexer practice
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  source --> skip ws --> match ident | op | string
                              |
                              v
                         Token + Span (exact escapes)
```

## Labs

- `lab_02_01_idents_ops` — Idents and ops
- `lab_02_02_string_escapes_exact` — String escapes exact

```bash
make lab 02-01
# or: cargo test -p m02_lexer_handwritten --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m02_lexer_handwritten` or `make lab 02`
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
