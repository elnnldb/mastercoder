# 17 — Delivery ops (schema evolution, migration)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All external systems (brokers, caches, vector stores, PLCs) are **in-process fakes** — the point is the mental model.

## Diagram

```text
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Labs

- `lab_17_01_schema_evolution` — Schema evolution compatibility
- `lab_17_02_migration_dual_write` — Dual-write migration sketch

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab XX` or `pytest XX-module/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Weakening tests to match a broken mental model.
- Treating the in-process fake as production Kafka/Redis/Modbus.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: Avro / Protocol Buffers schema evolution (industry)
- Full map: [REFERENCES.md](../REFERENCES.md)
