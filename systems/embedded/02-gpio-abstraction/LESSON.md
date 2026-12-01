# 02 — GPIO abstraction

Pins are not just bits — they have mode, pull, and debounce policy. A thin HAL
keeps application code portable across MCUs (and our host sim). Without it,
button bounce in the field doubles every command, and a pin-mux mistake bricks
a board spin that “worked on the eval kit.”

## Mental model

```
App  →  gpio_set_mode / read / write  →  HAL  →  MMIO
Debounce: sample over time, require N stable reads
```

## Rules that matter

1. Separate **direction / pull / alternate function** from “set high/low.”
2. Debounce in software (or hardware RC) — never treat raw edges as truth for UI.
3. Keep HAL seams thin so host tests can fake pins without linking vendor SDKs.
4. Document active-high vs active-low at the HAL boundary, not in every caller.

## Diagram

```text
  Application
       │  gpio_set_mode(PIN, IN_PULLUP)
       │  gpio_read(PIN) / gpio_write(PIN, 1)
       ▼
  ┌──────────── HAL ────────────┐
  │  portable pin IDs + modes   │
  │  debounce: sample window    │
  └─────────────┬───────────────┘
                ▼
         MMIO: MODER / PUPDR / ODR / IDR
                │
                ▼
            physical pad ── bounce ──┐
                                     │
         raw:  1 0 1 1 0 1 1 1 1 …   │
         stable after N matches ──────┘
```

## Labs

- `02-01` — Pin modes via HAL (`lab_02_01_pin_modes.c`)
- `02-02` — Debounce sketch + portability seam (`lab_02_02_debounce_hal.c`)

```bash
make lab ID=02-01
```

## Checkpoint

1. What three concerns should a GPIO HAL expose beyond “set bit on port”?
2. Why is a single edge interrupt often wrong for a mechanical button?
3. How does a HAL seam help host unit tests without a real MCU?
4. Where should active-low semantics live so apps do not hard-code polarity?
5. What happens if debounce samples too fast relative to bounce duration?

## Standards

- **PRIMARY:** Vendor GPIO docs; industry HAL practice
- See also track [REFERENCES.md](../REFERENCES.md)
