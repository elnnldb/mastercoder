# 14 — Production issues

## Mental model

```
Graceful shutdown, backpressure, FD limits kill servers in prod.
```

## Rules that matter

1. Drain in-flight work on SIGTERM.
2. Bound queues; shed load.
3. Raise/monitor RLIMIT_NOFILE consciously.

## Diagram

```text
  user request
       │
       ▼
  syscall
       │
       ▼
  kernel resource
```

## Labs

- `14-01` — Graceful shutdown
- `14-02` — Bounded backlog / FD budget

```bash
make lab ID=14-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is backpressure?
2. EMFILE recovery?
3. Order of closing listeners?

## Standards

- **PRIMARY:** Industry practice (production UNIX failure modes)
- See also track [REFERENCES.md](../REFERENCES.md)
