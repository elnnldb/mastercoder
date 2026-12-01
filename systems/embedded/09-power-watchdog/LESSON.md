# 09 — Power & watchdog

Power modes and watchdogs keep devices alive in the field. Feed the dog in the
right window. A WDT kicked from a lone ISR while the main loop is wedged ships
as a zombie product; sleep without waking the right clocks bricks comms until
battery pull.

## Mental model

Sleep drops clocks/peripherals to save energy; wake sources must be explicit.
Watchdogs reset runaway firmware; windowed WDTs punish both early and late feeds.
Brownout detectors catch voltage dips that corrupt RAM/flash writes.

## Diagram

```text
  Power ladder (sketch)
  RUN ──► SLEEP ──► DEEP SLEEP ──► STANDBY
   ▲         │            │            │
   └─────────┴── wake IRQ / RTC / pin ─┘

  Windowed WDT:
        too early          OK window         too late
    |·····FEED BAD····|====FEED OK====|·····RESET·····|
                      min               max

  Bad pattern:  ISR { kick_wdt(); } while main deadlocked
  Good pattern: kick only after proven forward progress in main/tasks
```

## Labs

- `09-01` — Sleep modes sketch (`lab_09_01_sleep_modes.c`)
- `09-02` — WDT feed / window + brownout note (`lab_09_02_wdt_window.c`)

```bash
make lab ID=09-01
```

## Checkpoint

1. Why is kicking the WDT from a high-rate ISR alone a production hazard?
2. What does a windowed watchdog punish that an open timeout does not?
3. Before entering deep sleep, what must you configure for a successful wake?
4. How can brownout during a flash write corrupt a device across reboot?
5. Where should “forward progress” be measured before feeding the dog?

## Standards

- **PRIMARY:** Vendor WDT/PMU; industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
