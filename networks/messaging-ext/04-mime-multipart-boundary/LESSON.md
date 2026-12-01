# 04 — MIME multipart boundary

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Content-Type boundary + bomb cap.

## Diagram

```text
  requirement / problem
       │
       ▼
  ADR (context → decision → consequences)
       │
       ▼
  module boundaries + quality gates
```

## Labs

- `04-01` — Boundary parse (`lab_04_01_boundary_parse`)
- `04-02` — Part bomb cap (`lab_04_02_part_bomb_cap`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 2045 / 2046 MIME multipart
- See also track [REFERENCES.md](../REFERENCES.md)
