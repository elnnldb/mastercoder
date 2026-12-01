# 19 — Reset cause catalog

Sticky reset flags tell you *why* you woke: POR, brownout, pin, WDT, software,
or low-power exit. Read them early, log them, then clear — or the next boot
inherits yesterday’s story and you chase ghosts.

## Mental model

Hardware ORs cause bits into a sticky register across reset. Firmware decodes
a primary cause for telemetry, then clears selected bits (W1C style).

## Diagram

```text
  Reset sources → sticky RCC/RCM flags
  ┌─────┬─────┬─────┬─────┬──────┬──────────┐
  │ POR │ BOR │ PIN │ WDT │ SOFT │ LOW_POWER│
  └──┬──┴──┬──┴──┬──┴──┬──┴──┬───┴────┬─────┘
     │     │     │     │     │        │
     └─────┴─────┴─────┴─────┴────────┘
                    │
              decode_primary()
                    │
              clear(mask)  ← do this after logging
```

## Labs

- `19-01` — Bit flags + decode (`lab_19_01_decode_cause.c`)
- `19-02` — Clear sticky bits (`lab_19_02_clear_sticky.c`)

```bash
make lab ID=19-01
```

## Checkpoint

1. Why clear sticky reset flags after reading them once at boot?
2. How do you prioritize when POR and WDT bits are both set?
3. What field failure does a lone WDT cause usually point at?
4. How does BOR differ from POR in a battery product?
5. Where should reset-cause logging live relative to clock/UART bring-up?

## Standards

- **PRIMARY:** Vendor RCC / RCM / reset-status registers
- See also track [REFERENCES.md](../REFERENCES.md)
