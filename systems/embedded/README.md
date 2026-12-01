# Embedded Master — hardcore bare-metal programmer track

Become an **expert embedded systems programmer** in portable C11: MMIO, GPIO,
interrupts, timers, UART, SPI/I2C sketches, DMA patterns, RTOS basics, power /
watchdog, faults, boot/OTA, driver architecture, host testing, production
issues, security/safety, toolchain delivery, clock tree, RTC, reset causes, and
ground/EMC design-review sketches — all runnable on **host** via a simulated HAL
(no MCU required for `make test`).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Sim HAL: [`sim/`](./sim/)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind. Mark TRACK only when you can *teach* the lab.

1. One module at a time.
2. `LESSON.md` → read lab (impl + why-comments) → `make lab ID=XX-YY` → re-type from memory.
3. Track in `progress/TRACK.md`. Re-do hard labs blind after 48h.
4. Capstones in [`projects/`](./projects/) prove expert level.

```bash
cd mastercoder/embedded
cc --version          # clang or gcc; C11
make lab ID=00-01     # one lab (links sim/*.c)
make test             # all labs
```

## Curriculum map

### A — Bare-metal floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Embedded mindset](./00-embedded-mindset/) | Flash/RAM/stack, volatile, masks |
| 01 | [MMIO registers](./01-mmio-registers/) | RMW, set/clear/toggle, RO/RW/W1C |
| 02 | [GPIO abstraction](./02-gpio-abstraction/) | Pin modes, debounce, HAL portability |
| 03 | [Interrupts](./03-interrupts/) | ISR vs main, critical sections, reentrancy |
| 04 | [Timers / SysTick](./04-timers-systick/) | Periodic tick, busy-wait vs IRQ, timeouts |
| 05 | [UART serial](./05-uart-serial/) | Ring TX/RX, overrun, framing |
| 06 | [SPI / I2C sketch](./06-spi-i2c-sketch/) | Transaction state machines (host-sim) |
| 07 | [DMA patterns](./07-dma-patterns/) | Buffer ownership handoff, completion |

### B — Systems behavior

| # | Module | Outcome |
|---|--------|---------|
| 08 | [RTOS basics](./08-rtos-basics/) | Cooperative tasks, mutex / prio inversion note |
| 09 | [Power / watchdog](./09-power-watchdog/) | Sleep sketch, WDT window, brownout note |
| 10 | [Faults & debug](./10-faults-debug/) | Hardfault capture, stack dump, asserts |
| 11 | [Boot / OTA](./11-boot-ota/) | Vector/reset model, A/B slots, CRC |

### C — Architecture & production

| # | Module | Outcome |
|---|--------|---------|
| 12 | [Drivers architecture](./12-drivers-architecture/) | Layered HAL, DIP for drivers |
| 13 | [XP & testing](./13-xp-testing/) | Host unit test, golden UART frames |
| 14 | [Production issues](./14-production-issues/) | Bus retry, bounded queues, degrade |
| 15 | [Security & safety](./15-security-safety/) | Const-time compare, secure boot hash |
| 16 | [Toolchain & delivery](./16-toolchain-delivery/) | Map parse, checksums, versioning |

### D — Platform bring-up & field physics

| # | Module | Outcome |
|---|--------|---------|
| 17 | [Clock tree](./17-clock-tree/) | HSI/HSE/PLL mux, dividers, gate fail-closed |
| 18 | [RTC calendar](./18-rtc-calendar/) | Counter + calendar, alarm, reject unset |
| 19 | [Reset cause catalog](./19-reset-cause-catalog/) | POR/BOR/PIN/WDT/SOFT/LOW_POWER decode + clear |
| 20 | [Ground return / EMC sketch](./20-ground-return-emc-sketch/) | Star-ground checklist, return-path bool gates |

## Capstones

See [`projects/`](./projects/): `blink-scheduler` · `uart-cli` · `sensor-pipeline` · `soft-watchdog` · `ota-slot-manager` · `hardfault-reporter`

## Rules

- Why > trivia. Volatile is for hardware / shared ISR state — not a mutex.
- Effects at the edges. Pure core when possible; MMIO stays in HAL.
- Expected fail → error codes; bugs → `assert` / fault path.
- Every IRQ that shares state with main needs a critical section story.
- YAGNI until second real use — then pattern.
- Host sim is a teacher, not silicon — verify assumptions on real hardware later.
