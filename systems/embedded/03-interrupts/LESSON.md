# 03 — Interrupts

ISRs preempt main. Shared state needs a story: atomic flags, queues, or critical
sections. In production, a “quick” printf or driver call from an ISR stalls the
bus, nested IRQs blow the stack, and non-reentrant HAL use from main + IRQ
corrupts transfer state under load only.

## Mental model

```
main loop  ←→  shared volatile state  ←→  ISR
critical section = mask IRQ briefly, mutate, unmask
```

## Rules that matter

1. Keep ISRs short — set flags / push queues, do work in main.
2. `volatile` ≠ atomic / ordered; still need critical sections for multi-word state.
3. Re-entering the same non-reentrant driver from ISR + main is undefined behavior in practice.
4. Mask the narrowest IRQ (or use lock-free SPSC queues) — do not globally disable forever.

## Diagram

```text
  time →
  MAIN:  .... work .... [crit] .... work .... drain queue ....
                          │
  IRQ:                    ▼ preempt
                     ┌──────────┐
                     │ ISR: ack │
                     │ push evt │
                     │ clear fl │
                     └────┬─────┘
                          │ return
                          ▼
  MAIN resumes (maybe mid-expression without barrier)

  Shared u32 flag: volatile OK for single word on many MCUs
  Shared struct {a,b}: need critical section or atomic protocol
```

## Labs

- `03-01` — ISR vs main flag handoff (`lab_03_01_isr_vs_main.c`)
- `03-02` — Critical sections & reentrancy pitfalls (`lab_03_02_critical_reentrancy.c`)

```bash
make lab ID=03-01
```

## Checkpoint

1. What belongs in an ISR versus the main loop for a typical UART RX path?
2. Why is `volatile` insufficient for updating a multi-field shared struct?
3. What fails if main and an ISR both call a non-reentrant `i2c_xfer()`?
4. How long should a critical section hold IRQ mask relative to ISR latency budgets?
5. How do you acknowledge a level-sensitive IRQ so it does not immediately re-enter?

## Standards

- **PRIMARY:** ARM NVIC / architecture manuals
- See also track [REFERENCES.md](../REFERENCES.md)
