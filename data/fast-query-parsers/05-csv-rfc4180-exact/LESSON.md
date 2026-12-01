# 05 — CSV RFC 4180 exact

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: quoted commas / CRLF — round-trip fields.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** **RFC 4180** CSV
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  record: a,"b,c","d""e"\r\n
       |
       v
  fields: ["a","b,c","d\"e"]  --> encode --> same bytes
```

## Labs

- `lab_05_01_quoted_commas` — Quoted commas
- `lab_05_02_crlf_roundtrip_fields` — CRLF round-trip fields

```bash
make lab 05-01
# or: cargo test -p m05_csv_rfc4180_exact --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m05_csv_rfc4180_exact` or `make lab 05`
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
