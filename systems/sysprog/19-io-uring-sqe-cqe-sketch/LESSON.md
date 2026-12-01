> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 19 — io_uring SQE/CQE sketch

## Mental model

io_uring submits SQEs and reaps CQEs. Hardcore mental model: ring slots, opcodes, and user_data correlation — host simulation only.

## Diagram

```text
  app ──SQE──► SQ ring ──kernel──► CQE ◄── CQ ring
         user_data correlates request/response
         opcode: READ/WRITE/NOP
```

## Labs

- `19-01` — see lab source
- `19-02` — see lab source

```bash
make lab ID=19-01
```

## Common Mistakes

Treating the sketch as production-ready; skipping bounds/caps; DIY kernel/crypto.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile input?
3. How does this connect to adjacent modules?
4. Why is FIDELITY labeled?

## Production depth

Ship only with named failure modes, bounded buffers, and measurable gates.

## Standards

- **PRIMARY:** Linux io_uring documentation (liburing)
- See also track [REFERENCES.md](../REFERENCES.md)
