# 07 — edit Host on a copy; preserve unmentioned fields

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Rewrite HTTP Host on a copied buffer; preserve other headers.

## Diagram

```text
  original ──copy──► working buffer
                         │
                         ▼ replace Host: value
                    other headers untouched
```

## Labs

- `07-01` — Rewrite Host on copy (`lab_07_01_rewrite_host_copy`)
- `07-02` — Unmentioned headers preserved (`lab_07_02_preserve_other_headers`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** RFC 9110 — Host header semantics; rewrite on copy
- See also track [REFERENCES.md](../REFERENCES.md)
