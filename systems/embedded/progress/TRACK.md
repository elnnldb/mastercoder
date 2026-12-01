# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Embedded mindset
- [ ] 00-01 Flash / RAM / stack
- [ ] 00-02 Volatile + bit masks

## 01 — MMIO registers
- [ ] 01-01 RMW set / clear / toggle
- [ ] 01-02 RO vs RW vs W1C

## 02 — GPIO abstraction
- [ ] 02-01 Pin modes HAL
- [ ] 02-02 Debounce sketch

## 03 — Interrupts
- [ ] 03-01 ISR vs main flag handoff
- [ ] 03-02 Critical sections / reentrancy

## 04 — Timers / SysTick
- [ ] 04-01 Periodic tick
- [ ] 04-02 Busy-wait vs IRQ timeout

## 05 — UART serial
- [ ] 05-01 Ring TX/RX
- [ ] 05-02 Overrun / framing

## 06 — SPI / I2C sketch
- [ ] 06-01 SPI transaction SM
- [ ] 06-02 I2C transaction SM

## 07 — DMA patterns
- [ ] 07-01 Buffer ownership handoff
- [ ] 07-02 Completion flags

## 08 — RTOS basics
- [ ] 08-01 Cooperative tasks
- [ ] 08-02 Mutex / priority inversion note

## 09 — Power / watchdog
- [ ] 09-01 Sleep modes sketch
- [ ] 09-02 WDT window + brownout note

## 10 — Faults & debug
- [ ] 10-01 Hardfault capture
- [ ] 10-02 Assert + stack dump fields

## 11 — Boot / OTA
- [ ] 11-01 Vector / reset model
- [ ] 11-02 A/B slots + CRC

## 12 — Drivers architecture
- [ ] 12-01 Layered HAL
- [ ] 12-02 Driver DIP

## 13 — XP & testing
- [ ] 13-01 Host driver unit test
- [ ] 13-02 Golden UART frames

## 14 — Production issues
- [ ] 14-01 Bus partial write / retry
- [ ] 14-02 Bounded queue degrade

## 15 — Security & safety
- [ ] 15-01 Constant-time-ish compare
- [ ] 15-02 Secure boot hash sketch

## 16 — Toolchain & delivery
- [ ] 16-01 Map parse
- [ ] 16-02 Artifact checksum / version

## 17 — Clock tree
- [ ] 17-01 Mux + dividers
- [ ] 17-02 Gate fail-closed

## 18 — RTC calendar
- [ ] 18-01 Counter + calendar
- [ ] 18-02 Alarm + reject unset

## 19 — Reset cause catalog
- [ ] 19-01 Decode cause flags
- [ ] 19-02 Clear sticky bits

## 20 — Ground return / EMC sketch
- [ ] 20-01 Star-ground continuity checklist
- [ ] 20-02 Return-path break detect

## Capstones
- [ ] blink-scheduler
- [ ] uart-cli
- [ ] sensor-pipeline
- [ ] soft-watchdog
- [ ] ota-slot-manager
- [ ] hardfault-reporter
