# 17 — Clock tree

Every peripheral rides a clock. Mux HSI/HSE/PLL, divide AHB/APB, then **gate**
before enable. Enabling UART with its gate off looks like “random hangs” on
silicon; on this host sim it fails closed so you learn the order once.

## Mental model

Source → PLL (optional) → AHB divider → APB divider → per-peripheral gate →
peripheral enable. Gates save power and stop accidental bus access to ungated IP.

## Diagram

```text
          ┌──── HSI (16 MHz)
          │
  mux ────┼──── HSE (8 MHz) ──► PLL ×9 (72 MHz)
          │         ▲
          └─────────┘  HSE must be ready

            │ sysclk = src / AHB_DIV
            ▼
         ┌─────┐
         │ AHB │──► APB = sysclk / APB_DIV
         └──┬──┘
            │
     ┌──────┼──────┐
     ▼      ▼      ▼
   GATE   GATE   GATE
   UART   SPI    I2C
     │      │      │
   EN?    EN?    EN?     ← fail-closed if gate OFF
```

## Labs

- `17-01` — HSI/HSE/PLL mux + dividers (`lab_17_01_mux_dividers.c`)
- `17-02` — Peripheral gate fail-closed (`lab_17_02_gate_fail_closed.c`)

```bash
make lab ID=17-01
```

## Checkpoint

1. Why must HSE be ready before selecting HSE or PLL as SYSCLK?
2. What does an AHB vs APB divider control for peripherals?
3. What happens if you set a peripheral enable bit with its clock gate off?
4. Why gate clocks at all instead of leaving every IP running?
5. Draw the path from crystal to UART baud-rate generator on your target MCU.

## Standards

- **PRIMARY:** Vendor RCC / clock-control TRM chapters
- See also track [REFERENCES.md](../REFERENCES.md)
