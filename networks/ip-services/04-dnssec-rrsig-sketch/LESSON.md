# 04 — DNSSEC RRSIG sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable IP services sketches (golden bytes; no live network). Defensive parse only.

## Mental model

DNSSEC RRSIG sketch.

## Diagram

```text
  Client                              Service
  │                                   │
  │  query / request
  │──────────────────────────►│
  │                                   │
  │  reply / response
  │◄──────────────────────────│
  │                                   │
```

## Labs

- `04-01` — RRSIG field layout (data only) (`lab_04_01_rrsig_fields`)
- `04-02` — Type covered + algorithm fields (`lab_04_02_type_covered_alg`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep wire formats real (not string catalogs)?
3. Do oversize counts/lengths fail closed?

## Standards

- **PRIMARY:** **RFC 4034** RRSIG — fields as data (**no** crypto forge)
- See also track [REFERENCES.md](../REFERENCES.md)
