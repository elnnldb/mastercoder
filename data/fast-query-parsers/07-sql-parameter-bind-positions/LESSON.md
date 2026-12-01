# 07 — SQL parameter bind positions

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: preserve original text + bind map.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** SQL parameter binding industry practice ($n / ?)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  "SELECT * FROM t WHERE id = $1 AND n = $2"
       |
       v
  original kept + binds: [(1,off..),(2,off..)]
```

## Labs

- `lab_07_01_bind_map_positions` — Bind map positions
- `lab_07_02_preserve_original_text` — Preserve original text

```bash
make lab 07-01
# or: cargo test -p m07_sql_parameter_bind_positions --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m07_sql_parameter_bind_positions` or `make lab 07`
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
