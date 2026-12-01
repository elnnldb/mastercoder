# 15 — Delivery conformance matrix

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

Delivery conformance matrix.

## Diagram

```text
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `15-01` — RFC coverage checklist (`lab_15_01_rfc_coverage_checklist`)
- `15-02` — Conformance gate pass/fail (`lab_15_02_conformance_gate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** RFC coverage checklist gate for delivery
- See also track [REFERENCES.md](../REFERENCES.md)
