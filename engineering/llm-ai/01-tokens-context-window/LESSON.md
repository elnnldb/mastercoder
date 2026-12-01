# 01 — Tokens & context window

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Tokens & context window.

## Diagram

```text
  tokenize + tools
       │
       ▼
  model step
       │
       ▼
  parse / act / respond
```

## Labs

- `01-01` — Token count estimate (`lab_01_01_count_estimate`)
- `01-02` — Truncate with budget (`lab_01_02_truncate_budget`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
