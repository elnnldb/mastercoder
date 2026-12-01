# 08 — JQL-like field ops

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: project=X AND status IN (…) sketch grammar.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Jira JQL docs (industry vocabulary) — sketch grammar only
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  project = DEMO AND status IN (Open, Done)
       |
       v
  And(Eq(project,DEMO), In(status,[Open,Done]))
```

## Labs

- `lab_08_01_project_eq` — project = X
- `lab_08_02_status_in_list` — status IN (...)

```bash
make lab 08-01
# or: cargo test -p m08_jql_like_field_ops --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m08_jql_like_field_ops` or `make lab 08`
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
