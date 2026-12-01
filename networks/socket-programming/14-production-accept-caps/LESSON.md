# 14 — Production accept caps

## Mental model

Accept storms exhaust fds/memory. Cap accepts per tick and bound connection slots.

## Diagram

```text
  while accepted < cap && listen ready:
      accept → slot or refuse
```

## Labs

- `14-01` / `14-02` — filled LTHW references (green on host)

```bash
make lab ID=14-01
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

- **PRIMARY:** Production socket server practice; fd limits
- See also track [REFERENCES.md](../REFERENCES.md)
