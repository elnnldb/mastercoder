> **FIDELITY:** Teaching sketch / host façade — synthetic FSM/byte fixtures; **not** a kernel TCP/IP stack.

# 22 — IP fragmentation / reassembly sketch

## Mental model

IPv4 fragments share an ID; MF bit + offset rebuild the datagram. Overlaps and bombs fail closed.

## Diagram

```text
  ID=9 offset=0 MF=1 | ID=9 offset=185 MF=0
           └────── reassembly buffer ──────┘
  reject: overlap / oversize / missing hole timeout
```

## Labs

- `22-01` / `22-02` — filled LTHW references

```bash
make lab ID=22-01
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

- **PRIMARY:** RFC 791 (IPv4 fragmentation); RFC 8200 (IPv6 — no frag in routers)
- See also track [REFERENCES.md](../REFERENCES.md)
