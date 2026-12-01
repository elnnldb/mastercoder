# 15 — Delivery conformance receipts

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Receipt status matrix; final vs intermediate.

## Diagram

```text
  bitstream / boxes
       │
       ▼
  parse headers
       │
       ▼
  access units / frames
```

## Labs

- `15-01` — Receipt status matrix (`lab_15_01_receipt_status_matrix`)
- `15-02` — Final vs intermediate (`lab_15_02_final_vs_intermediate`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** DLR / receipt status matrices (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
