# 05 — Partial read / write loops

## Mental model

TCP is a byte stream: one `send` may need multiple `recv`s. Always loop until framing says done.

## Diagram

```text
  want N bytes
    while got < N:
      r = recv(...)
      if r<=0: error/eof
      got += r
```

## Labs

- `05-01` / `05-02` — filled LTHW references (green on host)

```bash
make lab ID=05-01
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

- **PRIMARY:** POSIX.1 read/write/recv/send; Stevens UNP
- See also track [REFERENCES.md](../REFERENCES.md)
