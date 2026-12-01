> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 18 — eBPF map/program sketch

## Mental model

eBPF attaches tiny verified programs to hooks; maps hold shared state. Hardcore work models program type + map key/value caps — not loading real bytecode into a kernel.

## Diagram

```text
  hook (sock/trace/xdp)
       │
       ▼
  eBPF prog (verifier bounds)
       │
       ├─ lookup/update map
       └─ return verdict

  map: key_size × max_entries  → bomb cap
```

## Labs

- `18-01` — see lab source
- `18-02` — see lab source

```bash
make lab ID=18-01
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

- **PRIMARY:** Linux eBPF / libbpf documentation; BPF verifier concepts
- See also track [REFERENCES.md](../REFERENCES.md)
