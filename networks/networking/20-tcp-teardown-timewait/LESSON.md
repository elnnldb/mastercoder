> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 20 — TCP teardown + TIME-WAIT

## Mental model

FIN/ACK exchange closes; TIME-WAIT absorbs delayed segments. Simultaneous close is allowed.

## Diagram

```text
  ESTABLISHED ──FIN──► FIN_WAIT_1 ──ACK──► FIN_WAIT_2 ──FIN──► TIME_WAIT → CLOSED
  ESTABLISHED ──FIN──► CLOSE_WAIT ──FIN/ACK──► LAST_ACK → CLOSED
```

## Labs

- `20-01` / `20-02` — filled LTHW references

```bash
make lab ID=20-01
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

- **PRIMARY:** RFC 9293 (TCP connection termination)
- See also track [REFERENCES.md](../REFERENCES.md)
