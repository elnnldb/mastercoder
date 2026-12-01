# 11 — Unix domain stream

## Mental model

`AF_UNIX` SOCK_STREAM for local IPC. Unlink pathname sockets; abstract names are Linux-specific.

## Diagram

```text
  pathname socket file
  bind → listen → accept
  unlink on cleanup
```

## Labs

- `11-01` / `11-02` — filled LTHW references (green on host)

```bash
make lab ID=11-01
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

- **PRIMARY:** POSIX.1 AF_UNIX
- See also track [REFERENCES.md](../REFERENCES.md)
