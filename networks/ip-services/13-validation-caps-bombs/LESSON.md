# 13 — Validation caps / bombs

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

Validation caps / bombs.

## Diagram

```text
  Max QDCOUNT cap
       │
       ▼
  Option length caps
```

## Labs

- `13-01` — Max QDCOUNT cap (`lab_13_01_max_qdcount_cap`)
- `13-02` — Option length caps (`lab_13_02_option_length_caps`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** Defensive parse caps — max QDCOUNT / option length
- See also track [REFERENCES.md](../REFERENCES.md)
