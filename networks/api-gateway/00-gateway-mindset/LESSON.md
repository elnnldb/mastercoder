# 00 — Gateway mindset

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Gateway mindset.

## Diagram

```text
  client
       │
       ▼
  edge gateway (auth / route / limit)
       │
       ▼
  upstream service
```

## Labs

- `00-01` — Edge vs mesh vs BFF (`lab_00_01_edge_mesh_bff`)
- `00-02` — Fail-closed defaults (`lab_00_02_fail_closed_defaults`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Edge / service mesh / BFF placement; fail-closed ops defaults
- See also track [REFERENCES.md](../REFERENCES.md)
