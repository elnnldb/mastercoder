# 14 — Cardinality label cap

> **FIDELITY:** In-memory series registry cap — not a Prometheus TSDB cardinality admin.

## Mental model

Unbounded label values explode series; cap and reject before register.

## Diagram

```text
sample + labels
     │
series_key = name + labels
     │
new key AND count ≥ cap?
     │ yes → REJECT
     │ no  → accept / register
```

## Labs

- `14-01` — Label value allowlist/cap (`lab_14_01_label_value_cap`)
- `14-02` — Reject high-cardinality explosion (`lab_14_02_reject_cardinality_explosion`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Prometheus cardinality hygiene; OpenMetrics practice**
- Full map: [REFERENCES.md](../REFERENCES.md)
