# Host simulated HAL

Portable stand-in for MCU peripherals so labs run on macOS/Linux with `cc`.

| File | Role |
|------|------|
| `mmio.c/h` | Volatile register file + RO/RW/W1C classes |
| `irq.c/h` | ISR registration, pending, dispatch, critical sections |
| `uart.c/h` | TX/RX ring buffers, overrun, framing sticky |
| `systick.c/h` | Advanceable time + optional SYSTICK IRQ |
| `bus.c/h` | SPI/I2C transaction sketches |
| `sim.h` | Umbrella + `sim_reset_all()` |

Labs compile with `-I$(ROOT)` and link all `sim/*.c` via `scripts/run-lab.sh`.
