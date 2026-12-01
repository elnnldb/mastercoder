# 12 — OSPF Hello sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

OSPF Hello sketch.

## Diagram

```text
  OSPF packet header
       │
       ▼
  Hello fields sketch
```

## Labs

- `12-01` — OSPF packet header (`lab_12_01_ospf_header`)
- `12-02` — Hello fields sketch (`lab_12_02_hello_fields`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 2328** OSPFv2 — header + Hello (light)
- See also track [REFERENCES.md](../REFERENCES.md)
