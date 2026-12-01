# 11 — Circuit breaker sketch

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Circuit breaker sketch.

## Labs

- `11-01` — Closed/open (`lab_11_01_closed_open`)
- `11-02` — Half-open (`lab_11_02_half_open`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Circuit-breaker pattern (Nygard) — closed/open/half-open
- See also track [REFERENCES.md](../REFERENCES.md)
