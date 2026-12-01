# 03 — SBOM generate & consume


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

SBOMs start as purl inventories; consumers gate on banned or missing packages fail-closed.

## Mental model

purl list → gate

## Diagram

```text
  deps ──► purl list (SBOM sketch)
                  │
                  ▼
           consume gate
            ├─ empty? DENY
            └─ banned hit? DENY
                  │
                 ALLOW
```

## Labs

- `03-01` — purl list generate (`lab_03_01_purl_list`)
- `03-02` — SBOM consume gate (`lab_03_02_sbom_gate`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** SPDX / CycloneDX concepts; package-url (purl)
- See also track [REFERENCES.md](../REFERENCES.md)
