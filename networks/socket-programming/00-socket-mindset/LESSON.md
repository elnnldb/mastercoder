# 00 — Socket programming mindset

## Mental model

Sockets are **kernel-owned byte pipes** with an API: create → name → connect/listen → transfer → shutdown. Framing, timeouts, and backpressure are your job.

## Diagram

```text
  app
   │ socket/bind/listen/accept | connect
   ▼
  kernel TCP/UDP/Unix
   │
   ▼
  peer
```

## Labs

- `00-01` / `00-02` — filled LTHW references (green on host)

```bash
make lab ID=00-01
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

- **PRIMARY:** POSIX.1 sockets API; Stevens UNP concepts
- See also track [REFERENCES.md](../REFERENCES.md)
