# 13 — getaddrinfo dual-stack

## Mental model

`getaddrinfo` resolves names to addrinfo lists. Prefer it over `gethostbyname`. Filter family/socktype.

## Diagram

```text
  hints → getaddrinfo → addrinfo* list → connect/bind each
```

## Labs

- `13-01` / `13-02` — filled LTHW references (green on host)

```bash
make lab ID=13-01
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

- **PRIMARY:** POSIX.1 getaddrinfo; RFC 3493
- See also track [REFERENCES.md](../REFERENCES.md)
