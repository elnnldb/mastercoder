> **FIDELITY:** Teaching sketch / host façade — synthetic decision tables where noted; loopback labs use real Berkeley sockets on localhost.

# 07 — select multiplex sketch

## Mental model

`select` watches fd sets with a timeout. Sketch readiness counting — prefer `poll`/`epoll` in new code but know select.

## Diagram

```text
  fd_set readfds
  select(nfds, &readfds, ..., timeout)
  if set → recv
```

## Labs

- `07-01` / `07-02` — filled LTHW references (green on host)

```bash
make lab ID=07-01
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

- **PRIMARY:** POSIX.1 select
- See also track [REFERENCES.md](../REFERENCES.md)
