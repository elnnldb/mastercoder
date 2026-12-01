# Start here

Goal: **hardcore mastery** of Rust — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)  
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples**, not empty stubs. Each `lab_*.rs` has:

1. A short **Learn the hard way** header (mental model + failure modes)
2. A **full implementation** that passes the tests
3. Inline comments on *why* — moves, lifetimes, soundness, cancel, etc.

**Your job is not to invent from `todo!()`.** Your job is to:

1. Read `LESSON.md`
2. Read the lab top-to-bottom — predict what each line does
3. Cover the impl and re-type it from memory (or explain aloud)
4. Break it on purpose — change a lifetime / drop a `mem::take` — feel the compiler
5. Re-do blind after 48h; check `progress/TRACK.md`

No skipping to “it compiles.” If you cannot teach the lab, it is not done.

## Session 1 — ~60–90 min

```bash
cd rustmaster
./scripts/run-lab.sh 00-01
# equivalents: make lab 00-01   |   cargo lab 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-ownership/LESSON.md`
3. Study `00-01` … `00-04` — re-type or recite without looking
4. Check boxes in `progress/TRACK.md` only when you can explain (`./scripts/progress.sh`)

## Path

```
00–07   language floor
08–10   concurrency / async / unsafe
11–14   SOLID / patterns / FP / XP
15–21   PRODUCTION HARDCORE ← failures, cargo, security, publish, otel, shutdown, config
projects/  proof (incl. publish-crate)
```

## Coach prompts

- “I failed 00-02 — draw the borrow graph the test enforces.”
- “Map 15-01 cancellation onto a tokio `JoinHandle` abort.”
- “Drill: `Result` vs `panic!` for parse-not-found.”
- “Why is unbounded `tokio::spawn` a production incident?”
- “Review my `pub` surface before `cargo publish --dry-run`.”
- “Do I need `unsafe` here? Argue YAGNI / safe alternative.”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-ownership/src/lab_00_01_move_semantics.rs`, read the **Learn the hard way** header + impl, run `./scripts/run-lab.sh 00-01`, then blank and rebuild.
