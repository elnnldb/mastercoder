> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 17 — RDMA verbs sketch

## Mental model

RDMA moves bytes with verbs (post send/recv, poll CQ) and memory regions. Sketch the QP state and MR bounds — not InfiniBand hardware.

## Diagram

```text
  QP: IDLE → RTR → RTS
  MR: lkey + addr + length  (bounds check)
  post_send → CQ completion
```

## Labs

- `17-01` — see lab source
- `17-02` — see lab source

```bash
make lab ID=17-01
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

- **PRIMARY:** RDMA verbs / IB verbs conceptual model (OFA)
- See also track [REFERENCES.md](../REFERENCES.md)
