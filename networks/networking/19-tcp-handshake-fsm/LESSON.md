> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 19 — TCP three-way handshake FSM

## Mental model

SYN → SYN-ACK → ACK establishes a connection. Invalid flag/state combos fail closed.

## Diagram

```text
  CLOSED ──SYN──► SYN_SENT
  LISTEN ──SYN──► SYN_RCVD ──ACK──► ESTABLISHED
  SYN_SENT ──SYN-ACK──► ESTABLISHED
```

## Labs

- `19-01` / `19-02` — filled LTHW references

```bash
make lab ID=19-01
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

- **PRIMARY:** RFC 9293 (TCP)
- See also track [REFERENCES.md](../REFERENCES.md)
