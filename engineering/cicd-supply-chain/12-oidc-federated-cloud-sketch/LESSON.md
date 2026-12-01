# 12 — OIDC federated cloud sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Federated cloud access trusts OIDC aud/sub claims — mismatch fails closed.

## Mental model

token claims aud/sub

## Diagram

```text
  OIDC token claims
        ├─ iss
        ├─ aud  ── must match cloud audience
        └─ sub  ── must match repo/ref subject
              │
              ▼
         validate → assume role / DENY
```

## Labs

- `12-01` — OIDC claims fields (`lab_12_01_oidc_claims`)
- `12-02` — Claim validate (`lab_12_02_oidc_validate`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** OIDC federated identity to cloud (aud/sub) concepts
- See also track [REFERENCES.md](../REFERENCES.md)
