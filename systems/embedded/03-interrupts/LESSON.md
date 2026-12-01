# 03 — Interrupts

ISRs preempt main. Shared state needs a story: atomic flags, queues, or critical sections.

## Mental model

```
main loop  ←→  shared volatile state  ←→  ISR
critical section = mask IRQ briefly, mutate, unmask
```

## Rules that matter

1. Keep ISRs short — set flags / push queues, do work in main.
2. `volatile` ≠ atomic / ordered; still need critical sections for multi-word state.
3. Re-entering the same non-reentrant driver from ISR + main is undefined behavior in practice.

## Labs

- `03-01` — ISR vs main flag handoff
- `03-02` — Critical sections & reentrancy pitfalls

```bash
make lab ID=03-01
```

## Standards

- **PRIMARY:** ARM NVIC / architecture manuals
- See also track [REFERENCES.md](../REFERENCES.md)
