# 07 — ASN.1 DER strict

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

## Labs

- `lab_07_01_reject_indefinite` — Reject indefinite length
- `lab_07_02_der_length_form` — Enforce shortest DER length

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m07_asn1_der_strict` or `make lab 07`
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

- **PRIMARY:** ITU-T X.690 DER; RFC 5280 (X.509 usage)
- See also track [REFERENCES.md](../REFERENCES.md)
