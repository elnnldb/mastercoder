# 15 — Delivery socket gate

## Mental model

Ship only when timeouts, partial I/O loops, graceful shutdown, and accept caps are proven.

## Diagram

```text
  checklist
  □ timeouts
  □ read/write loops
  □ shutdown
  □ accept caps
```

## Labs

- `15-01` / `15-02` — filled LTHW references (green on host)

```bash
make lab ID=15-01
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

- **PRIMARY:** Delivery readiness for socket services
- See also track [REFERENCES.md](../REFERENCES.md)
