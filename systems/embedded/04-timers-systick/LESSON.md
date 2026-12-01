# 04 — Timers / SysTick

Time is a first-class resource: timeouts, debouncing, schedulers, WDT windows.
Busy-waiting a “short” delay inside a high-priority path freezes comms under
prod load; a tick that wraps or stalls leaves every timeout either never firing
or always expired.

## Mental model

```
busy-wait: spin until now >= deadline (blocks everything)
IRQ tick: ISR counts; main reacts (cooperative scheduling fuel)
```

## Rules that matter

1. Prefer tick/IRQ-driven deadlines for anything longer than microseconds.
2. Compare times with wrap-safe unsigned math: `(now - start) >= timeout`.
3. One system tick source; do not mix SysTick ms and a free-running timer without conversion.
4. Busy-wait only when you must (short spin, IRQ off, or no tick yet at boot).

## Diagram

```text
  Busy-wait timeout                 IRQ tick timeout
  ─────────────────                 ────────────────
  now = 0                           SysTick ISR: ticks++
  while (now < T) {                 main:
    now = read();                     if ((ticks - t0) >= N) fire();
    /* CPU stuck here */              /* other work runs */
  }

  Wrap-safe elapsed (uint32_t):
    start=0xFFFFFFF0, now=0x00000020
    now - start == 0x30  ✓  (unsigned)

  Bad signed compare across wrap → false “not yet” forever
```

## Labs

- `04-01` — Periodic tick (`lab_04_01_periodic_tick.c`)
- `04-02` — Busy-wait vs interrupt-driven timeout (`lab_04_02_timeout_busy_vs_irq.c`)

```bash
make lab ID=04-01
```

## Checkpoint

1. When is busy-wait acceptable, and when does it break production systems?
2. How do you compute elapsed time safely across a 32-bit tick wrap?
3. What does a SysTick ISR typically provide to the main loop?
4. Why is mixing two unrelated free-running counters without conversion dangerous?
5. How does an IRQ-driven timeout enable cooperative scheduling vs a spin loop?

## Standards

- **PRIMARY:** ARM SysTick; vendor timer IP docs
- See also track [REFERENCES.md](../REFERENCES.md)
