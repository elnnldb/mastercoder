# 16 — Delivery monitoring conformance

> **FIDELITY:** Conformance checklist gate — not a certification product.

## Mental model

Ship only when probes, metrics, and SLO artifacts all pass the checklist.

## Diagram

```text
      delivery gate
           │
   ┌───────┼────────┐
   ▼       ▼        ▼
probes  metrics   SLO
pass?   pass?     pass?
   │       │        │
   └───────┴────────┘
           │
      ALL pass → ALLOW else BLOCK
```

## Labs

- `16-01` — Probes + metrics checklist (`lab_16_01_probes_metrics_checklist`)
- `16-02` — SLO checklist gate (`lab_16_02_slo_checklist_gate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: SRE delivery readiness; companion se-arch + unified-logging**
- Full map: [REFERENCES.md](../REFERENCES.md)
