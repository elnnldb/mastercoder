> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 23 — PMTU / ICMP frag-needed

## Mental model

DF + ICMP Fragmentation Needed (or PTB) signals path MTU. Shrink effective MSS/PMTU; do not blackhole.

## Diagram

```text
  send DF=1 oversized
       │
       ▼
  ICMP type3 code4 (+ next-hop MTU)
       │
       ▼
  cache pmtu = min(old, advertised)
```

## Labs

- `23-01` / `23-02` — filled LTHW references

```bash
make lab ID=23-01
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

- **PRIMARY:** RFC 1191 / RFC 8201 (PMTUD); ICMP dest-unreach frag-needed
- See also track [REFERENCES.md](../REFERENCES.md)
