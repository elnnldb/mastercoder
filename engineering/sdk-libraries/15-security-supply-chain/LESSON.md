# 15 — Supply chain security

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
Focus: **building SDKs and libraries** others consume — stable surfaces, versioning, packaging, docs.

## Diagram

```text
  asset / DFD
       │
       ▼
  STRIDE / abuse cases
       │
       ▼
  controls → verify in CI / review
```

## Labs

- `lab_15_01_sbom_fields` — SBOM fields
- `lab_15_02_deny_yanked` — Deny yanked

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 15` or `cargo test -p m15_security_supply_chain --lib`.
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Shipping app-shaped crates (env/`main`/process) as libraries.
- Expanding the public surface without a SemVer decision.
- Stringly errors and unvalidated builders that fail on first request.
- Retries on non-idempotent calls without an Idempotency-Key.
- Docs/examples that drift from the real API.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Cross-links

- Architecture tradeoffs: [`../../se-arch/`](../../se-arch/)
- Schema / codegen craft: [`../../../data/schema-codegen/`](../../../data/schema-codegen/)
- Language delivery: [`../../../languages/rust/18-crate-delivery/`](../../../languages/rust/18-crate-delivery/), [`../../../languages/java/`](../../../languages/java/), [`../../../languages/python/`](../../../languages/python/)

## Standards

- Primary: NTIA SBOM / SPDX; Cargo yanked crates practice
- Full map: [REFERENCES.md](../REFERENCES.md)
