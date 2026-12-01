# 03 — Prompt templates & vars

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Prompt templates & vars.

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

- `03-01` — Mustache-like render (`lab_03_01_mustache_render`)
- `03-02` — Missing-var fail (`lab_03_02_missing_var_fail`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
