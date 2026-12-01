# sensor-pipeline

## Goal

Sample a fake I2C sensor on a period, push readings into a bounded queue, drop oldest under load.

## Layout

```
projects/sensor-pipeline/
  Makefile
  src/main.c
  src/sensor.c
  src/sensor.h
  src/queue.c
  src/queue.h
  tests/test_pipeline.c
```

## Acceptance

- [ ] Sensor driver uses injected `i2c_port_t` (DIP)
- [ ] Queue capacity fixed; overflow drops + metric
- [ ] Pipeline runs under systick advances in a host test

## Non-goals

Calibration UI, floating-point filters.

## Depends

Modules 04, 06, 12, 14.
