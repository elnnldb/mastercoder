# 06 — SPI / I2C transaction sketches

Buses are state machines. Think START → ADDR/CS → DATA → STOP, and handle NACKs.

## Labs

- `06-01` — SPI transaction SM
- `06-02` — I2C transaction SM

```bash
make lab ID=06-01
```

## Standards

- **PRIMARY:** SPI (industry de facto); I²C NXP UM10204
- See also track [REFERENCES.md](../REFERENCES.md)
