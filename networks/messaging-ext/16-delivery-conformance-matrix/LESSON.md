# 16 — Delivery conformance matrix

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Protocol coverage checklist gate.

## Diagram

```text
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `16-01` — Coverage checklist (`lab_16_01_coverage_checklist`)
- `16-02` — Gate pass/fail (`lab_16_02_gate_pass_fail`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Interop coverage checklist (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
