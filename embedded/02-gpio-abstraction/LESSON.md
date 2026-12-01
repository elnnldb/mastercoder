# 02 — GPIO abstraction

Pins are not just bits — they have mode, pull, and debounce policy. A thin HAL
keeps application code portable across MCUs (and our host sim).

## Mental model

```
App  →  gpio_set_mode / read / write  →  HAL  →  MMIO
Debounce: sample over time, require N stable reads
```

## Labs

- `02-01` — Pin modes via HAL
- `02-02` — Debounce sketch + portability seam

```bash
make lab ID=02-01
```

## Standards

- **PRIMARY:** Vendor GPIO docs; industry HAL practice
- See also track [REFERENCES.md](../REFERENCES.md)
