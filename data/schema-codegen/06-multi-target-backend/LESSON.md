# 06 — Multi-target Emitter trait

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

- `lab_06_01_emitter_trait` — Emitter trait
- `lab_06_02_dispatch_targets` — Dispatch targets

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m06_multi_target_backend` or `make lab 06`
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

- **PRIMARY:** Industry practice (protoc plugins / OpenAPI Generator generators)
- See also track [REFERENCES.md](../REFERENCES.md)
