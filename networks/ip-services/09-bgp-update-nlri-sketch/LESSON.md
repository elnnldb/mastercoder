# 09 — BGP UPDATE NLRI

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

BGP UPDATE NLRI.

## Labs

- `09-01` — Prefix length encode (`lab_09_01_prefix_encode`)
- `09-02` — NLRI parse sketch (`lab_09_02_nlri_parse_sketch`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 4271** UPDATE/NLRI — prefix length encode
- See also track [REFERENCES.md](../REFERENCES.md)
