# 04 — Hexagonal / clean architecture

## Mental model

```
Architecture is reversible decisions + feedback loops, not framework fashion.
```

## Rules that matter

1. Write acceptance criteria before code.
2. Boundaries beat cleverness; measure coupling.
3. Production feedback (SLOs, incidents) closes the loop.

## Diagram

```text
  bitstream / boxes
       │
       ▼
  parse headers
       │
       ▼
  access units / frames
```

## Labs

- `04-01 Ports & adapters`
- `04-02 Use-case flow`

```bash
make lab 04
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What decision does this module force you to make explicit?
2. What fails in production if you skip the boundary?
3. How would you teach this lab in five minutes?

## Standards

- Primary: Hexagonal / Clean Architecture (industry)
- Full map: [REFERENCES.md](../REFERENCES.md)
