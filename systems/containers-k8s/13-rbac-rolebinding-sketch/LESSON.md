# 13 — RBAC RoleBinding sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

Role rules grant verbs on resources; RoleBinding attaches subjects to a Role.

## Diagram

```text
  Role.rules[]  (apiGroups, resources, verbs)
       ▲
       │ references
  RoleBinding.subjects[] ──► User / Group / SA
       │
       ▼
  allow(subject, verb, resource)?
```

## Labs

- `13-01` — Role rules (`lab_13_01_role_rules`)
- `13-02` — Binding subject (`lab_13_02_binding_subject`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Kubernetes RBAC Role / RoleBinding
- See also track [REFERENCES.md](../REFERENCES.md)
