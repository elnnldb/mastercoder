# 00 — LLM / AI mindset

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

LLM / AI mindset.

## Diagram

```text
  prompt + tools + memory
       │
       ▼
  model / agent loop
       │
       ▼
  grounded response
```

## Labs

- `00-01` — Model vs system (`lab_00_01_model_vs_system`)
- `00-02` — Nondeterminism & eval culture (`lab_00_02_nondeterminism_eval`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
