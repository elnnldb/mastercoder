# 02 — Chat message schema

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Chat message schema.

## Diagram

```text
  messages[]: system / user / assistant / tool
       │ validate roles + length
       ▼
  model completion ──► append assistant
```

## Labs

- `02-01` — System/user/assistant/tool roles (`lab_02_01_roles`)
- `02-02` — Conversation order validate (`lab_02_02_conversation_validate`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
