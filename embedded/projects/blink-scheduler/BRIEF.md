# blink-scheduler

## Goal

Cooperative scheduler that blinks N pins at independent periods using the SysTick sim.

## Layout

```
projects/blink-scheduler/
  Makefile
  src/main.c
  src/sched.c
  src/sched.h
  src/gpio_hal.c
  src/gpio_hal.h
  tests/test_sched.c
```

## Acceptance

- [ ] Register at least 2 blink tasks with different periods
- [ ] `sched_run_once` advances only due work
- [ ] GPIO writes go through a HAL (no raw indices in app code)
- [ ] Host test proves pin toggles at expected tick counts

## Non-goals

Preemptive RTOS, PWM hardware.

## Depends

Modules 02, 04, 08, 12.
