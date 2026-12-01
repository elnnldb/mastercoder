# 13 — Testing oracle

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

Production systems use **asn1c**, commercial ASN.1 compilers, **protoc**, and **OpenAPI Generator**.
These labs teach the **compiler pipeline mental model** — they do not replace ITU toolchains.

Cross-link encodings: [`../../data-formats/ASN1_ENCODING.md`](../../data-formats/ASN1_ENCODING.md),
[`../../data-formats/REFERENCES.md`](../../data-formats/REFERENCES.md).

## Diagram

```text
  schema source
       │ parse
       ▼
  AST / IR
       │ type map
       ▼
  generated encode / decode / types
```

## Labs

- `lab_13_01_field_set_extract` — Field-set extract
- `lab_13_02_compare_emitters` — Compare emitters

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m13_testing_oracle` or `make lab 13`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Emitting target syntax straight from schema text (skipping IR).
- Treating “ASN.1 bytes” as one encoding (must attach BER/DER/COER/PER).
- Confusing teaching stubs with production asn1c/protoc output.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- **PRIMARY:** Industry practice (multi-generator conformance oracles)
- See also track [REFERENCES.md](../REFERENCES.md)
