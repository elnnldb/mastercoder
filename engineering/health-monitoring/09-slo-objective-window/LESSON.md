# 09 — SLO objective window

> **FIDELITY:** Windowed compliance sketch — not a multi-window burn dashboard.

## Mental model

An SLO is SLI ≥ target over a time window; compliance is measured.

## Diagram

```text
window [t0 .. t1]
     │
     ▼
SLI(window)  ?≥?  target (e.g. 0.999)
     │
compliant | breach
```

## Labs

- `09-01` — Target + window (`lab_09_01_target_and_window`)
- `09-02` — Compliance calc (`lab_09_02_compliance_calc`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Google SRE workbook (SLO)**
- Full map: [REFERENCES.md](../REFERENCES.md)
