# 01 — Berkeley API map

## Mental model

`socket` → `bind`/`connect` → `listen`/`accept` → `send`/`recv` → `shutdown`/`close`. Wrong order is undefined behavior in practice.

## Diagram

```text
  client: socket → connect → send/recv → close
  server: socket → bind → listen → accept* → send/recv → close
```

## Labs

- `01-01` / `01-02` — filled LTHW references (green on host)

```bash
make lab ID=01-01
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

- **PRIMARY:** POSIX.1 <sys/socket.h>
- See also track [REFERENCES.md](../REFERENCES.md)
