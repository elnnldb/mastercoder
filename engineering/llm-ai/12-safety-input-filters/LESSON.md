# 12 — Safety input filters

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

Ingress filters redact PII and refuse obvious injection patterns before the model runs. Skipping them dumps secrets into prompts and logs; pair with egress filters (module 13) so the full path is ingress → model → egress, fail-closed at both edges.

## Mental model

Safety input filters on the path into the model.

## Diagram

```text
  user / tool input
         │
         ▼
  ┌──────────────────┐
  │ INGRESS filters  │  PII redact, injection heuristics
  │ (module 12)      │  allow / redact / block
  └────────┬─────────┘
           │ pass
           ▼
  ┌──────────────────┐
  │      MODEL       │
  └────────┬─────────┘
           │
           ▼
  ┌──────────────────┐
  │ EGRESS filters   │  toxicity / PII gate (module 13)
  │                  │  allow / redact / block
  └────────┬─────────┘
           │
           ▼
        response
```

## Labs

- `12-01` — PII pattern redact (`lab_12_01_pii_redact`)
- `12-02` — Injection heuristic defense (`lab_12_02_injection_heuristic`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
