# Start here

Goal: **hardcore mastery** of embedded systems C — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples**, not empty stubs. Each `lab_*.c` has:

1. A short **Learn the hard way** header (mental model + failure modes)
2. A **full implementation** that passes the tests
3. Inline comments on *why* — volatile, ISR safety, ownership, timeouts, etc.

**Your job is not to invent from empty TODOs.** Your job is to:

1. Read `LESSON.md`
2. Read the lab top-to-bottom — predict what each line does
3. Cover the impl and re-type it from memory (or explain aloud)
4. Break it on purpose — drop `volatile`, skip a critical section, ignore overrun — feel the failure
5. Re-do blind after 48h; check `progress/TRACK.md`

No skipping to “it compiles.” If you cannot teach the lab, it is not done.

## Session 1 — ~60–90 min

```bash
cd mastercoder/embedded
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-embedded-mindset/LESSON.md`
3. Study `00-01` … `00-02` — re-type or recite without looking
4. Peek at `sim/` — this is your fake silicon
5. Check boxes in `progress/TRACK.md` only when you can explain

## Path

```
00–07   bare-metal floor (MMIO → DMA)
08–11   systems behavior (RTOS → OTA)
12–16   architecture / production / security / delivery
17–20   clock tree / RTC / reset causes / ground-EMC review
projects/  proof (briefs — you build)
```

## Coach prompts

- “I failed 01-02 — which register class did I treat as RW?”
- “Who owns this DMA buffer after START?”
- “Is this shared with an ISR? Where is the critical section?”
- “What happens on UART overrun — drop, overwrite, or backpressure?”
- “Why is busy-wait wrong here but fine for a 2 µs pulse?”
- “Draw the A/B slot state machine before coding OTA.”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-embedded-mindset/lab_00_01_flash_ram_stack.c`, read the header + impl, run `make lab ID=00-01`, then blank and rebuild.
