# 02 — Pipes & FIFO

## Mental model

```
Pipe = kernel buffer + two FDs; FIFO has a pathname; both are unidirectional byte streams.
```

## Rules that matter

1. Close unused ends or writers never see EOF.
2. PIPE_BUF atomicity for small writes.
3. FIFO open blocks until both ends present (unless O_NONBLOCK).

## Diagram

```text
  writer ──► pipe/FIFO buffer ──► reader
                 │ capacity / blocking
```

## Labs

- `02-01` — Anonymous pipe
- `02-02` — Named FIFO round-trip

```bash
make lab ID=02-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why close the unused pipe end?
2. When is a write atomic?
3. Difference pipe vs socketpair?

## Standards

- **PRIMARY:** POSIX.1 pipes and FIFOs
- See also track [REFERENCES.md](../REFERENCES.md)
