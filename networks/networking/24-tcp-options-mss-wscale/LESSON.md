> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 24 — TCP options MSS / window scale

## Mental model

MSS and WS options negotiate segment size and window scaling during SYN. Reject truncated option lists.

## Diagram

```text
  TCP options after base 20B header
  kind=2 len=4 MSS | kind=3 len=3 WS | kind=0 EOL | kind=1 NOP
```

## Labs

- `24-01` / `24-02` — filled LTHW references

```bash
make lab ID=24-01
```

## Common Mistakes

Confusing wire byte order with host; skipping state validation; treating sketches as a full stack.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed?
3. How does it connect to IP vs TCP vs sockets tracks?
4. What production symptom appears when this is wrong?

## Production depth

Named failure modes, bounded buffers, and assertable gates before ship.

## Standards

- **PRIMARY:** RFC 9293; RFC 7323 (TCP window scale)
- See also track [REFERENCES.md](../REFERENCES.md)
