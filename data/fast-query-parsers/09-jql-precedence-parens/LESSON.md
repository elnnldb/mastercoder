# 09 — JQL precedence & parens

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: AND/OR precedence + parens.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Jira JQL operator precedence (industry); PEG practice
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  A OR B AND C     =>  Or(A, And(B,C))
  (A OR B) AND C   =>  And(Or(A,B), C)
```

## Labs

- `lab_09_01_and_or_precedence` — AND/OR precedence
- `lab_09_02_parens_grouping` — Parens grouping

```bash
make lab 09-01
# or: cargo test -p m09_jql_precedence_parens --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m09_jql_precedence_parens` or `make lab 09`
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
