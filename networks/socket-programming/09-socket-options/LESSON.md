# 09 — Socket options

## Mental model

`SO_REUSEADDR`, `TCP_NODELAY`, `SO_KEEPALIVE`, `SO_RCVTIMEO` change production behavior. Set before connect/listen as required.

## Diagram

```text
  setsockopt(fd, level, opt, ...)
  SOL_SOCKET / IPPROTO_TCP
```

## Labs

- `09-01` / `09-02` — filled LTHW references (green on host)

```bash
make lab ID=09-01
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

- **PRIMARY:** POSIX.1 setsockopt; TCP_NODELAY (Nagle)
- See also track [REFERENCES.md](../REFERENCES.md)
