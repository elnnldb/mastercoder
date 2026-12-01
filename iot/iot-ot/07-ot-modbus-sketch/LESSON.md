# 07 — OT Modbus sketch (educational ADU)


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All external systems (brokers, caches, vector stores, PLCs) are **in-process fakes** — the point is the mental model.

## Diagram

```text
  field device / PLC
       │ telemetry / control
       ▼
  gateway / broker
       │
       ▼
  historian / cloud / HMI
  (IT/OT boundary + safety interlocks)
```

## Labs

- `lab_07_01_modbus_adu_build` — Build Modbus ADU (educational)
- `lab_07_02_modbus_adu_parse` — Parse Modbus ADU (educational)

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

- **PRIMARY:** Modbus Application Protocol (Modbus.org)
- See also track [REFERENCES.md](../REFERENCES.md)
