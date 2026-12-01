# 06 — SPI / I2C transaction sketches

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Buses are state machines. Think START → ADDR/CS → DATA → STOP, and handle NACKs.
In production, a driver that ignores NACK or leaves CS asserted hangs the whole
shared bus — one flaky sensor takes down every device on the line until reset.

## Mental model

SPI is full-duplex shift with chip-select framing. I²C is address + ACK/NACK
with START/STOP (or RESTART) ownership of a multi-drop bus. Both need explicit
timeouts and a documented abort path when slaves disappear.

## Diagram

```text
  SPI transaction                         I²C write + read
  ---------------                         ----------------
  CS↓                                     S  ADDR+W  A  REG  A
  shift MOSI ←→ MISO (N clocks)           Sr ADDR+R  A  DATA A  P
  CS↑
                                          A = ACK, N = NACK, S/Sr/P = start/restart/stop

  SPI SM sketch:     IDLE → SELECT → XFER → DESELECT → IDLE
  I²C SM sketch:     IDLE → START → ADDR → DATA* → STOP → IDLE
                              │                │
                              └── on NACK ─────┴──► ABORT / STOP

  Shared bus failure mode:
    master ignores NACK → keeps clocking → bus stuck / lockup
```

## Labs

- `06-01` — SPI transaction SM (`lab_06_01_spi_txn_sm.c`)
- `06-02` — I2C transaction SM (`lab_06_02_i2c_txn_sm.c`)

```bash
make lab ID=06-01
```

## Checkpoint

1. What frames an SPI transfer on the wire, and why must CS return idle between devices?
2. What should an I²C master do when the slave NACKs the address byte?
3. Why model SPI/I²C drivers as explicit state machines instead of blocking nests?
4. How does a RESTART (Sr) differ from STOP+START in a register-read sequence?
5. What production failure appears when one driver leaves the bus mid-transaction?

## Standards

- **PRIMARY:** SPI (industry de facto); I²C NXP UM10204
- See also track [REFERENCES.md](../REFERENCES.md)
