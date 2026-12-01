# 05 — SMSC routing sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

MSISDN prefix → SMSC route table.

## Diagram

```text
  request (method + path + headers)
       │
       ▼
  route table (priority / specificity)
       │
       ▼
  plugin chain → upstream
```

## Labs

- `05-01` — MSISDN prefix route (`lab_05_01_msisdn_prefix_route`)
- `05-02` — Longest-prefix match (`lab_05_02_longest_prefix_match`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** SMSC MSISDN routing practice (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
