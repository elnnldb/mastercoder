# 12 — Attestation evidence sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.**

## Mental model

Quote/measure fields as structured data; completeness gate before trust.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `12-01` — Quote / measure fields (`lab_12_01_quote_measure_fields`)
- `12-02` — Evidence completeness gate (`lab_12_02_evidence_completeness`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / correct-use only)?

## Standards

- **PRIMARY:** Attestation / TPM-like evidence (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
