# 06 — RAG chunking

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

RAG chunking.

## Diagram

```text
  query ──► embed ──► retrieve chunks
                           │
                           ▼
                    prompt + context ──► model ──► answer
```

## Labs

- `06-01` — Fixed-size chunker (`lab_06_01_fixed_size_chunks`)
- `06-02` — Overlap window chunker (`lab_06_02_overlap_window`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
