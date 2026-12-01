# 07 — RAG retrieve & rank sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

RAG grounds generation in retrieved chunks so answers cite a corpus instead of inventing facts. Weak retrieve-then-rank (bad embeddings, no top-k discipline) injects irrelevant context and is a primary hallucination amplifier in production assistants.

## Mental model

RAG retrieve & rank sketch.

## Diagram

```text
  query
    │
    ▼
  embed(query) ──► vector search ──► candidate chunks
                                          │
                                          ▼
                                    score / re-rank
                                          │
                                          ▼
                                     top-k context
                                          │
                                          ▼
                               prompt = query + context
                                          │
                                          ▼
                                      generate
```

## Labs

- `07-01` — Cosine-like score (`lab_07_01_cosine_score`)
- `07-02` — Top-k retrieve (`lab_07_02_top_k`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
