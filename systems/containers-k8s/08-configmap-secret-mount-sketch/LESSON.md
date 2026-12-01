# 08 — ConfigMap / Secret mount sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

ConfigMaps mount as files/env; Secrets must never appear in logs.

## Diagram

```text
  ConfigMap.data ──► volume mount / env
  Secret.data    ──► volume mount / env
                         │
                         ▼
                   log redact: ***
```

## Labs

- `08-01` — ConfigMap mount (`lab_08_01_configmap_mount`)
- `08-02` — Secret not logged (`lab_08_02_secret_not_logged`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes ConfigMap / Secret mount semantics; secret redaction
- See also track [REFERENCES.md](../REFERENCES.md)
