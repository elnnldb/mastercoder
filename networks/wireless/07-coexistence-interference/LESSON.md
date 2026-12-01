# 07 — Coexistence / interference

Duty-cycle collisions and quiet-channel selection.

## Diagram

```text
  input
       │
       ▼
  update / physics
       │
       ▼
  render
```

## Labs

- `07-01` — Collision sim
- `07-02` — Busy score

```bash
make lab ID=07-01
```

## Checkpoint

1. How do aligned periods maximize collisions?
2. Quietest bin metric?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** IEEE 802.15.2; industry 2.4 GHz coexistence practice
- See also track [REFERENCES.md](../REFERENCES.md)
