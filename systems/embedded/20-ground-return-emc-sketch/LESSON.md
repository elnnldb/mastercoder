# 20 — Ground return / EMC sketch (design review)

**Ethics:** This module is a **defensive design-review checklist** only. It models
continuity and return-path integrity as boolean gates for firmware/hardware
bring-up reviews. It is **not** guidance for hardware attacks, jamming, or
intentional EMI abuse.

Noisy resets, flaky ADCs, and “random” I2C NACKs often trace to broken return
paths or daisy-chained grounds — not mysterious firmware. Encode the review as
data so CI/docs can fail closed when a checklist item is open.

## Mental model

Star ground: each noisy/quiet domain returns to a single star point. A break in
any return path is a bool gate that fails the review. Continuity checklist items
must all pass before calling the layout “shippable.”

## Diagram

```text
        MCU DGND ──┐
        Sensor AGND ──┤
        Motor PGND ───┼──► ★ star point ──► chassis / supply return
        Cable shield ─┘         │
                                │
                         return-path OK?

  Checklist (all must be true):
    [ ] star continuity MCU↔star
    [ ] star continuity sensor↔star
    [ ] no daisy-chain motor→sensor→MCU
    [ ] shield drain bonded once
    [ ] return path unbroken under connector flex
```

## Labs

- `20-01` — Star-ground continuity checklist (`lab_20_01_star_continuity.c`)
- `20-02` — Return-path break detect (`lab_20_02_return_path_break.c`)

```bash
make lab ID=20-01
```

## Checkpoint

1. Why prefer a star return over daisy-chaining grounds through sensors?
2. What symptom might a broken cable return produce at the MCU?
3. Why is this module a review model and not a substitute for EMC lab testing?
4. How can firmware still help (brownout, retries) when layout is marginal?
5. What ethical boundary does “defensive design review only” draw?

## Standards

- **PRIMARY:** Industry EMC / grounding practice (IPC, vendor HW app notes)
- See also track [REFERENCES.md](../REFERENCES.md)
