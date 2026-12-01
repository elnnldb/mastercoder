# Start here

Goal: **hardcore mastery** of C — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples**, not empty stubs. Each `lab_*.c` has:

1. A short **Learn the hard way** header (mental model + failure modes)
2. A **full implementation** that passes the tests
3. Inline comments on *why* — ownership, aliasing, UB, cleanup, etc.

**Your job is not to invent from empty TODOs.** Your job is to:

1. Read `LESSON.md`
2. Read the lab top-to-bottom — predict what each line does
3. Cover the impl and re-type it from memory (or explain aloud)
4. Break it on purpose — drop a free, widen a cast, race a mutex — feel the failure
5. Re-do blind after 48h; check `progress/TRACK.md`

No skipping to “it compiles.” If you cannot teach the lab, it is not done.

## Session 1 — ~60–90 min

```bash
cd mastercoder/c
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-basics/LESSON.md`
3. Study `00-01` … `00-02` — re-type or recite without looking
4. Check boxes in `progress/TRACK.md` only when you can explain

## Path

```
00–07   language floor
08–09   pthreads / undefined behavior
10–13   SOLID / patterns / XP / errors
14–19   PRODUCTION HARDCORE ← failures, cmake, security, delivery, signals, sockets
projects/  proof (briefs — you build)
```

## Coach prompts

- “I failed 01-02 — draw the pointer/alias graph the test enforces.”
- “Where does ownership of this buffer transfer?”
- “Is this signed overflow UB or well-defined unsigned wrap?”
- “Why is unbounded `realloc` growth a production incident?”
- “Review my public header before shipping a `.a` / `.so`.”
- “Do I need a vtable here? Argue YAGNI / function-pointer alternative.”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-basics/lab_00_01_types_ops.c`, read the header + impl, run `make lab ID=00-01`, then blank and rebuild.
