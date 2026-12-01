# 02 — sockaddr IPv4 / IPv6

## Mental model

`sockaddr_in` / `sockaddr_in6` + `inet_pton` / `ntohs`. Dual-stack servers often bind IPv6 with `IPV6_V6ONLY=0` policy — know the bytes.

## Diagram

```text
  sockaddr_storage
       ├─ AF_INET  sin_port + sin_addr
       └─ AF_INET6 sin6_port + sin6_addr
```

## Labs

- `02-01` / `02-02` — filled LTHW references (green on host)

```bash
make lab ID=02-01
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

- **PRIMARY:** POSIX.1; RFC 3493 (getaddrinfo / IPv6 advanced API)
- See also track [REFERENCES.md](../REFERENCES.md)
