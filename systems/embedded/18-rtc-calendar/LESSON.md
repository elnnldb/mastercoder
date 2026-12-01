# 18 — RTC calendar

Wall time survives sleep when the RTC domain does. A free-running second
counter plus calendar fields feeds alarms and logs. Reading calendar before the
clock is set ships garbage timestamps; alarms on an unset RTC never wake you.

## Mental model

Set calendar once (or after VBAT restore) → counter advances with time → alarm
compares against the absolute counter. Reject get/alarm APIs while unset.

## Diagram

```text
  VBAT / LSE domain
  ┌──────────────────────────────┐
  │  calendar Y-M-D h:m:s        │
  │  counter (seconds since set) │──► alarm_at ?
  │  SET flag                    │      │
  └──────────────────────────────┘      ▼
                                   alarm_fired
```

## Labs

- `18-01` — Counter + calendar fields (`lab_18_01_counter_calendar.c`)
- `18-02` — Alarm compare + reject unset (`lab_18_02_alarm_unset.c`)

```bash
make lab ID=18-01
```

## Checkpoint

1. Why refuse `get_calendar` before the clock is set?
2. What does an absolute counter buy you vs only calendar compare for alarms?
3. How does RTC domain power differ from the main VDD rail?
4. What breaks if firmware assumes leap-year logic the hardware lacks?
5. Where should “time valid” be gated before writing audit logs?

## Standards

- **PRIMARY:** Vendor RTC / calendar chapters
- See also track [REFERENCES.md](../REFERENCES.md)
