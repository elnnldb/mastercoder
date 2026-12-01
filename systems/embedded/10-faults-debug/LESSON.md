# 10 — Faults & debug

When the CPU faults, you need a breadcrumb: stacked registers, fault status,
assert policy. Without a capture path, field HardFaults become “unit died” RMAs;
with a bad assert that loops without dumping, you still learn nothing at 3 a.m.

## Mental model

Fault entry stacks a frame (or more); fault status registers name the cause.
Asserts should freeze or reset **after** recording PC/LR/sp and a short reason.
Debuggers (SWD/JTAG) help on the bench; production needs non-intrusive breadcrumbs.

## Diagram

```text
  HardFault entry (Cortex-M sketch)

  running code → FAULT
       │
       ▼
  hardware stacks: R0 R1 R2 R3 R12 LR PC xPSR
       │
       ▼
  HardFault_Handler:
    read CFSR / HFSR / BFAR / MMFAR
    copy stacked PC/LR to RAM breadcrumb
    optional: reset or BKPT for debugger

  Assert policy:
    assert(cond) → log file:line + dump → __disable_irq(); for(;;)
    or → request orderly reset with reason code in retained RAM
```

## Labs

- `10-01` — Hardfault capture sketch (`lab_10_01_hardfault_capture.c`)
- `10-02` — Stack dump fields + assert strategy (`lab_10_02_assert_stackdump.c`)

```bash
make lab ID=10-01
```

## Checkpoint

1. Which stacked register usually tells you the instruction that faulted?
2. What do CFSR/BFAR-style registers add beyond the stacked PC?
3. Why must production asserts leave a breadcrumb instead of a bare infinite loop?
4. When is an immediate reset better than hanging in the fault handler?
5. How do SWD/JTAG sessions differ from field breadcrumb strategies?

## Standards

- **PRIMARY:** ARM fault architecture; industry SWD/JTAG practice
- See also track [REFERENCES.md](../REFERENCES.md)
