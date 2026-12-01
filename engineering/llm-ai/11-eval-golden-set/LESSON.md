# 11 — Eval golden set

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Eval golden set.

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

- `11-01` — Expected contains gate (`lab_11_01_contains_gate`)
- `11-02` — Regex gate (`lab_11_02_regex_gate`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
