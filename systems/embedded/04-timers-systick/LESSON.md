# 04 — Timers / SysTick

Time is a first-class resource: timeouts, debouncing, schedulers, WDT windows.

## Mental model

```
busy-wait: spin until now >= deadline (blocks everything)
IRQ tick: ISR counts; main reacts (cooperative scheduling fuel)
```

## Labs

- `04-01` — Periodic tick
- `04-02` — Busy-wait vs interrupt-driven timeout

```bash
make lab ID=04-01
```

## Standards

- **PRIMARY:** ARM SysTick; vendor timer IP docs
- See also track [REFERENCES.md](../REFERENCES.md)
