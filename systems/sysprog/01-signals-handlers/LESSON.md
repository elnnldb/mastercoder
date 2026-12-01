# 01 — Signals & handlers

## Mental model

```
Signals interrupt; handlers run async; only async-signal-safe calls allowed.
```

## Rules that matter

1. Prefer sigaction over signal().
2. Use self-pipe or volatile sig_atomic_t for event-loop integration.
3. Mask carefully during critical sections.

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

- `01-01` — sigaction + mask
- `01-02` — Self-pipe / flag shutdown

```bash
make lab ID=01-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Name three async-signal-safe functions.
2. Why is malloc unsafe in a handler?
3. What does SA_RESTART change?

## Standards

- **PRIMARY:** POSIX.1 signals (sigaction / async-signal-safety)
- See also track [REFERENCES.md](../REFERENCES.md)
