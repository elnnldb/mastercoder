# 02 — ASN.1 → Rust/Java type table

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

Production systems use **asn1c**, commercial ASN.1 compilers, **protoc**, and **OpenAPI Generator**.
These labs teach the **compiler pipeline mental model** — they do not replace ITU toolchains.

Cross-link encodings: [`../../data-formats/ASN1_ENCODING.md`](../../data-formats/ASN1_ENCODING.md),
[`../../data-formats/REFERENCES.md`](../../data-formats/REFERENCES.md).

## Diagram

```text
  sample (quarantine)
       │
       ├── magic / headers / strings
       ├── yara-like rules
       └── behavioral sketch
              │
              ▼
         IOC + report (no execution of live malware here)
```

## Labs

- `lab_02_01_asn1_to_rust` — ASN.1 → Rust
- `lab_02_02_asn1_to_java` — ASN.1 → Java

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m02_type_mapping` or `make lab 02`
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

- **PRIMARY:** ITU-T X.680 types; industry language mappings
- See also track [REFERENCES.md](../REFERENCES.md)
