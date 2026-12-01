> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 25 — TCP slow start vs congestion avoidance

## Mental model

Below ssthresh: exponential cwnd growth (slow start). At/above: linear CA. Loss sets ssthresh and drops cwnd.

## Diagram

```text
  cwnd
   │   /|  CA
   │  / | /
   │ /  |/
   │/ SS
   └──────── flight
```

## Labs

- `25-01` / `25-02` — filled LTHW references

```bash
make lab ID=25-01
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

- **PRIMARY:** RFC 5681 (TCP congestion control)
- See also track [REFERENCES.md](../REFERENCES.md)
