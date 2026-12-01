# 08 — poll multiplex

## Mental model

`poll` scales better than select's FD_SETSIZE footgun. Wait for `POLLIN` with timeout.

## Diagram

```text
  pollfd { fd, events:POLLIN }
  poll(...) → revents & POLLIN
```

## Labs

- `08-01` / `08-02` — filled LTHW references (green on host)

```bash
make lab ID=08-01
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

- **PRIMARY:** POSIX.1 poll
- See also track [REFERENCES.md](../REFERENCES.md)
