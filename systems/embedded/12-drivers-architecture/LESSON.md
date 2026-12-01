# 12 — Drivers architecture

Layer hardware: App → Driver → HAL → MMIO. Invert dependencies so drivers are
testable on host. When apps call vendor register macros directly, every board
spin forks the product code — and CI cannot catch regressions without silicon.

## Mental model

App policy stays above transport; drivers encode protocol; HAL hides MMIO/porting.
Depend on interfaces (function tables / headers), not concrete register maps.
Porting a new MCU should swap HAL, not rewrite business logic.

## Diagram

```text
  ┌──────────── App / policy ────────────┐
  │  “read temp every 1s, alarm if hot”  │
  └─────────────────┬────────────────────┘
                    │ uses API
  ┌─────────────────▼────────────────────┐
  │  Driver (sensor protocol, retries)   │
  └─────────────────┬────────────────────┘
                    │ ops: read/write/delay
  ┌─────────────────▼────────────────────┐
  │  HAL / bus port (SPI/I2C/GPIO)       │
  └─────────────────┬────────────────────┘
                    │
           MMIO / host fake

  DIP: Driver → depends on ← BusOps interface
       Host test supplies FakeBus; MCU supplies HalBus
```

## Labs

- `12-01` — Layered HAL (`lab_12_01_layered_hal.c`)
- `12-02` — Dependency inversion for drivers (`lab_12_02_driver_dip.c`)

```bash
make lab ID=12-01
```

## Checkpoint

1. What belongs in the driver layer versus the HAL layer?
2. How does depending on a `BusOps` interface enable host tests?
3. Why is scattering CMSIS register writes through app code a portability tax?
4. What should change when you bring up a new MCU with the same sensor?
5. Where do retries and protocol state machines live in this layering?

## Standards

- **PRIMARY:** Industry practice (driver layering)
- See also track [REFERENCES.md](../REFERENCES.md)
