# 16 — Schema registry sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.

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

- `lab_16_01_schema_id_lookup` — Schema id lookup
- `lab_16_02_compat_check` — Compat check on register

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m16_delivery_schema_registry_sketch` or `make lab 16`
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

- **PRIMARY:** Industry practice (schema registry patterns)
- See also track [REFERENCES.md](../REFERENCES.md)
