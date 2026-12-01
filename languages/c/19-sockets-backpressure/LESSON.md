# 19 — Sockets & Backpressure

TCP servers that block forever on `read` hang under slow clients. Bound wait
time (`SO_RCVTIMEO` / `select`). Under load, an unbounded accept→work path OOMs;
a **bounded work queue** applies backpressure (block or refuse) before the
kernel backlog is the only limit.


## Diagram

```text
client ──▶ socket ──▶ kernel buffers ──▶ server
                 │
            full buffer → block / EAGAIN
  apply backpressure: stop read · slow producer
```

## Labs

- `19-01` — TCP echo with read timeout
- `19-02` — Bounded accept / work queue

## Checkpoint

1. What happens to a worker stuck in `read` with no timeout during shutdown?
2. How does a full work queue protect memory vs just shrinking `listen` backlog?
3. When would you refuse (`EAGAIN`-style) vs block the acceptor?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
