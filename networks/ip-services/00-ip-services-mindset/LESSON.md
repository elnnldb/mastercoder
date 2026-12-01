# 00 — IP services mindset

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

IP services mindset.

## Diagram

```text
  host / resolver
       │
       ▼
  ICMP / DNS / DHCP …
       │
       ▼
  reachability
```

## Labs

- `00-01` — Control-plane vs data-plane (`lab_00_01_control_vs_data_plane`)
- `00-02` — Fail-closed parse defaults (`lab_00_02_fail_closed_parse`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** Control-plane vs data-plane services; fail-closed parse defaults
- See also track [REFERENCES.md](../REFERENCES.md)
