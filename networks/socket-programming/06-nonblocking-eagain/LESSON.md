# 06 — Nonblocking + EAGAIN

## Mental model

`O_NONBLOCK` makes `recv` return `EAGAIN`/`EWOULDBLOCK` when empty — multiplexor must retry.

## Diagram

```text
  nonblock recv
    empty → EAGAIN → poll/epoll wait
    data  → process
```

## Labs

- `06-01` / `06-02` — filled LTHW references (green on host)

```bash
make lab ID=06-01
```

## Common Mistakes

Ignoring partial `read`/`write`; treating `close` as graceful shutdown; blocking forever without timeouts; assuming one `accept` drains the backlog.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/slow peers?
3. How does it connect to the next module?
4. Which socket option or API call is load-bearing in production?

## Production depth

Named failure modes, bounded buffers, and measurable gates (timeouts, caps, assertable loops) before ship.

## Standards

- **PRIMARY:** POSIX.1 fcntl O_NONBLOCK
- See also track [REFERENCES.md](../REFERENCES.md)
