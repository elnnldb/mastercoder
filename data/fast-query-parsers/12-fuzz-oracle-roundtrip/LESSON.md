# 12 — Fuzz oracle roundtrip

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: encode→parse→encode equality for subset.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (encode/parse oracles; property tests)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  value --encode--> bytes --parse--> value' --encode--> bytes'
                         assert value==value' && bytes==bytes'
```

## Labs

- `lab_12_01_encode_parse_encode` — Encode→parse→encode
- `lab_12_02_oracle_subset_equality` — Oracle subset equality

```bash
make lab 12-01
# or: cargo test -p m12_fuzz_oracle_roundtrip --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m12_fuzz_oracle_roundtrip` or `make lab 12`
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
