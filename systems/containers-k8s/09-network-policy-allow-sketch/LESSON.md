# 09 — NetworkPolicy allow sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Default-deny + explicit allow from podSelector / ports.

## Diagram

```text
  NetworkPolicy
    ├── podSelector (applies to)
    └── ingress[]
          ├── from.podSelector
          └── ports
                 │
                 ▼
            allow | deny
```

## Labs

- `09-01` — Pod selector allow (`lab_09_01_pod_selector_allow`)
- `09-02` — Ingress rule eval (`lab_09_02_ingress_rule_eval`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes NetworkPolicy ingress allow semantics
- See also track [REFERENCES.md](../REFERENCES.md)
