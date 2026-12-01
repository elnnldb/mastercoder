# 12 — Server architectures

## Mental model

```
Thread-per-conn scales with threads; event loop multiplexes many FDs in one thread.
```

## Rules that matter

1. Know when to pick which.
2. Hybrid: accept thread + worker pool.
3. Backpressure beats unbounded accept.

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

- `12-01` — Thread-per-conn sketch
- `12-02` — Event-loop dispatch

```bash
make lab ID=12-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Cost of a thread?
2. C10k problem?
3. Where does accept backlog fit?

## Standards

- **PRIMARY:** Industry practice; POSIX sockets APIs
- See also track [REFERENCES.md](../REFERENCES.md)
