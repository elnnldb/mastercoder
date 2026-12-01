# 10 — Query normalize canonical

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: whitespace collapse without changing semantics.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (canonicalization without semantic change)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  "a   =   1\tAND\n b=2"  -->  "a = 1 AND b = 2"
  (ops/idents/strings unchanged semantically)
```

## Labs

- `lab_10_01_whitespace_collapse` — Whitespace collapse
- `lab_10_02_semantics_preserved` — Semantics preserved

```bash
make lab 10-01
# or: cargo test -p m10_query_normalize_canonical --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m10_query_normalize_canonical` or `make lab 10`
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
