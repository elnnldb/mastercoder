# 15 — Observability trace spans

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Observability trace spans.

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

- `15-01` — Prompt/completion span fields (`lab_15_01_span_fields`)
- `15-02` — Redact span fields (`lab_15_02_redact_spans`)

```bash
make lab 15-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
