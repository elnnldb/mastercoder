# 17 — Prompt versioning & canary

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Prompt versioning & canary.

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

- `17-01` — Prompt id + semver (`lab_17_01_prompt_semver`)
- `17-02` — Canary % (`lab_17_02_canary_percent`)

```bash
make lab 17-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
