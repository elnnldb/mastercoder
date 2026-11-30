# Start here

Goal: **hardcore mastery** of modern C++ — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)  
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples**, not empty stubs. Each `lab_*.cpp` has:

1. A short **Learn the hard way** header (mental model + failure modes)
2. A **full implementation** that passes the tests
3. Inline comments on *why* — ownership, lifetime, UB, exception safety, etc.

**Your job is not to invent from `TODO`.** Your job is to:

1. Read `LESSON.md`
2. Read the lab top-to-bottom — predict what each line does
3. Cover the impl and re-type it from memory (or explain aloud)
4. Break it on purpose — drop a `virtual`, forget `std::move`, skip a lock — feel the bug
5. Re-do blind after 48h; check `progress/TRACK.md`

No skipping to “it compiles.” If you cannot teach the lab, it is not done.

## Session 1 — ~60–90 min

```bash
cd mastercoder/cpp
make lab LAB=00-01
# equivalent: ./scripts/run-lab.sh 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-value-semantics/LESSON.md`
3. Study `00-01` … `00-02` — re-type or recite without looking
4. Check boxes in `progress/TRACK.md` only when you can explain (`make progress`)

## Path

```
00–05   language floor (values, RAII, OOP, templates, STL, smart ptrs)
06–08   errors / threads / moves
09–12   SOLID / patterns / ranges-FP / XP
13–18   PRODUCTION HARDCORE ← failures, CMake, security, delivery, shutdown, resilience
projects/  proof
```

## Coach prompts

- “I failed 02-01 — draw the object layout before and after slicing.”
- “Map 06-01 strong guarantee onto a production config reload.”
- “Drill: exception vs `Result` for parse-not-found.”
- “Why is unbounded retry a production incident?”
- “Review my public headers before tagging v1.0.0.”
- “Do I need a raw `new` here? Argue RAII / smart pointer.”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-value-semantics/lab_00_01_copy_assign.cpp`, read the header + impl, run `make lab LAB=00-01`, then blank and rebuild.
