# 06 — ASN.1 BER TLV

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

## Labs

- `lab_06_01_parse_tlv` — Parse BER TLV
- `lab_06_02_nested_sequence` — Nested SEQUENCE walk

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m06_asn1_ber_tlv` or `make lab 06`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Treating truncation as a hard error (or vice versa).
- Allocating from attacker-controlled lengths without caps.
- Skipping golden vectors after a “quick refactor.”

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- **PRIMARY:** ITU-T X.680 (ASN.1); X.690 (BER)
- See also track [REFERENCES.md](../REFERENCES.md)
