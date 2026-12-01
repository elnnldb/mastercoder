> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 21 — TCP sliding window

## Mental model

Sender may transmit up to `min(cwnd, rwnd)` unacked bytes. ACK advances left edge.

## Diagram

```text
  ----[una----nxt----una+wnd]----►
        send window
  ACK una' advances left edge
```

## Labs

- `21-01` / `21-02` — filled LTHW references

```bash
make lab ID=21-01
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

- **PRIMARY:** RFC 9293 (flow control / windows)
- See also track [REFERENCES.md](../REFERENCES.md)
