# 04 — ECS archetype sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Entity id + sparse components map sketch.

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

- `04-01` — Entity id allocator (`lab_04_01_entity_id`)
- `04-02` — Sparse component store (`lab_04_02_sparse_components`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Data-Oriented Design (Mike Acton) / Unity DOTS concepts
- See also track [REFERENCES.md](../REFERENCES.md)
