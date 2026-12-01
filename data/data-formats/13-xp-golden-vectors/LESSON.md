# 13 — XP golden vectors

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

## Diagram

```text
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `lab_13_01_golden_varint` — Golden varint vectors
- `lab_13_02_golden_tlv` — Golden TLV vectors

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m13_xp_golden_vectors` or `make lab 13`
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

- **PRIMARY:** Industry practice (golden test vectors)
- See also track [REFERENCES.md](../REFERENCES.md)
