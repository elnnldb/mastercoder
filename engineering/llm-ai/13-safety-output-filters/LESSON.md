# 13 — Safety output filters

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

Egress gates catch toxic or PII-bearing model output before it reaches users or logs. Ingress alone is not enough: the model can still emit secrets from context, so fail-closed egress completes the ingress → model → egress pipeline from module 12.

## Mental model

Safety output filters after generation.

## Diagram

```text
  model completion
         │
         ▼
  ┌──────────────────┐
  │ toxicity sketch  │── block ──► safe refusal
  └────────┬─────────┘
           │ pass
           ▼
  ┌──────────────────┐
  │ PII egress gate  │── redact / block
  └────────┬─────────┘
           │ pass
           ▼
      client / log

  (full path: ingress → model → egress — see module 12 diagram)
```

## Labs

- `13-01` — Toxicity egress sketch (`lab_13_01_toxicity_sketch`)
- `13-02` — PII egress gate (`lab_13_02_pii_egress`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
