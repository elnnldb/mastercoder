# 10 — UDP datagrams

## Mental model

UDP is message-oriented: one `recvfrom` ≈ one datagram (when buffer large enough). No connect required (optional connected UDP).

## Diagram

```text
  sendto(peer) → recvfrom(buf, &peer)
  truncation if buf too small
```

## Labs

- `10-01` / `10-02` — filled LTHW references (green on host)

```bash
make lab ID=10-01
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

- **PRIMARY:** POSIX.1 UDP / SOCK_DGRAM
- See also track [REFERENCES.md](../REFERENCES.md)
