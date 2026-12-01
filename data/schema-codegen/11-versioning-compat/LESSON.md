# 11 — Versioning / compatibility

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

Production systems use **asn1c**, commercial ASN.1 compilers, **protoc**, and **OpenAPI Generator**.
These labs teach the **compiler pipeline mental model** — they do not replace ITU toolchains.

Cross-link encodings: [`../../data-formats/ASN1_ENCODING.md`](../../data-formats/ASN1_ENCODING.md),
[`../../data-formats/REFERENCES.md`](../../data-formats/REFERENCES.md).

## Diagram

```text
  MAJOR.MINOR.PATCH
       │
       ├── MAJOR: breaking
       ├── MINOR: additive compat
       └── PATCH: fix compat

  public surface ⊆ semver contract
```

## Labs

- `lab_11_01_additive_fields` — Additive fields
- `lab_11_02_reserved_tags` — Reserved tags

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m11_versioning_compat` or `make lab 11`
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

- **PRIMARY:** Industry practice (schema evolution); protobuf reserved / additive OPTIONAL
- See also track [REFERENCES.md](../REFERENCES.md)
