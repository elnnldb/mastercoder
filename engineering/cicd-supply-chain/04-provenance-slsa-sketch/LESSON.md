# 04 — Provenance SLSA sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

SLSA provenance names the builder and lists materials (source digests) consumed by the build.

## Mental model

builder id / materials

## Diagram

```text
  provenance predicate
        ├─ builder.id (https://…)
        └─ materials[]
              ├─ uri
              └─ digest
```

## Labs

- `04-01` — Builder id (`lab_04_01_builder_id`)
- `04-02` — Materials list (`lab_04_02_materials_list`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** SLSA provenance vocabulary
- See also track [REFERENCES.md](../REFERENCES.md)
