# Start here

Goal: **hardcore mastery** of software engineering & architecture — requirements,
boundaries, SOLID/hexagonal/DDD sketches, evolution, SRE, and delivery platforms —
in **Rust**.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green (`cargo test` / `make lab`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/engineering/se-arch
make lab 00-01
# or: cargo test -p m00_eng_mindset_quality --lib
```

## Path

```
00–04   mindset, requirements/ADRs, modules, SOLID, hexagonal
05–09   DDD, events, APIs, testing pyramid, CI gates
10–15   SRE, strangler, tradeoffs, incidents, XP, platform
projects/  proof
```

## Next action

Open `00-eng-mindset-quality/src/lab_00_01_definition_of_done.rs`, run green, then wipe and rebuild.
