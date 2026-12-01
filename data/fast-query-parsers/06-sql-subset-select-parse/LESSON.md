# 06 — SQL subset SELECT parse

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: SELECT … WHERE AST; reject unknown.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** SQL grammar concepts (SELECT/WHERE subset); PEG / recursive-descent
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  SELECT a,b FROM t WHERE x = 1
       |
       v
  Ast::Select{cols, from, where?}
       |
       v
  unknown keyword / junk --> Err (reject)
```

## Labs

- `lab_06_01_select_where_ast` — SELECT WHERE AST
- `lab_06_02_reject_unknown` — Reject unknown

```bash
make lab 06-01
# or: cargo test -p m06_sql_subset_select_parse --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m06_sql_subset_select_parse` or `make lab 06`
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
