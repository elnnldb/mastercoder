# 13 — pipeline stage borrows input slices

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Zero-copy slice pipeline: stages borrow input without owning copies.

## Diagram

```text
  &'a [u8] frame
       │
       ▼ Stage::parse(&'a) → View<'a>
       │
       ▼ Stage::classify(&View<'a>) → Classified<'a>
       ▲ no forced copy of accepted bytes
```

## Labs

- `13-01` — Single stage borrows frame (`lab_13_01_pipeline_borrow_stage`)
- `13-02` — Chained borrow stages (`lab_13_02_stage_chain_lifetimes`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** Zero-copy DPI pipeline practice — borrow slices across stages
- See also track [REFERENCES.md](../REFERENCES.md)
