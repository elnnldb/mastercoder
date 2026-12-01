# 03 — TCP listen / accept

## Mental model

Bind loopback ephemeral port, listen, accept one client. Backlog is a queue depth, not infinite.

## Diagram

```text
  listen_fd ──accept──► conn_fd
       │
    backlog N
```

## Labs

- `03-01` / `03-02` — filled LTHW references (green on host)

```bash
make lab ID=03-01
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

- **PRIMARY:** POSIX.1 listen/accept; TCP backlog behavior
- See also track [REFERENCES.md](../REFERENCES.md)
