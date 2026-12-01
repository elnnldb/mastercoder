# 08 — BGP OPEN/KEEPALIVE

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

BGP OPEN/KEEPALIVE.

## Labs

- `08-01` — Marker / length / type (`lab_08_01_marker_len_type`)
- `08-02` — OPEN fields + KEEPALIVE (`lab_08_02_open_keepalive`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 4271** BGP-4 — marker/len/type + OPEN/KEEPALIVE
- See also track [REFERENCES.md](../REFERENCES.md)
