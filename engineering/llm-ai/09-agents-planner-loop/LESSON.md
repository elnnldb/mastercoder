# 09 — Agents planner loop

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

Planner agents iterate plan → act → observe until a goal or budget is hit. Without a hard max-steps abort, a confused loop burns tokens and tools forever—the runaway-agent failure mode every production agent runtime must gate.

## Mental model

Agents planner loop.

## Diagram

```text
                 ┌──────────────────────┐
                 │        PLAN          │
                 │  (next action / goal)│
                 └──────────┬───────────┘
                            │
                            ▼
                 ┌──────────────────────┐
                 │         ACT          │
                 │  tool / API / write  │
                 └──────────┬───────────┘
                            │
                            ▼
                 ┌──────────────────────┐
                 │       OBSERVE        │
                 │  result → memory     │
                 └──────────┬───────────┘
                            │
              steps < max? ─┼─ yes ──► back to PLAN
                            │
                           no
                            ▼
                         ABORT / DONE
```

## Labs

- `09-01` — Plan→act→observe SM (`lab_09_01_plan_act_observe`)
- `09-02` — Max steps abort (`lab_09_02_max_steps`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
