# Start here

Goal: **hardcore mastery** of Java on the JVM — language depth through production delivery.

This track is **Learn-The-Hard-Way**: study **filled labs**, run tests (green), then **HARD MODE** — wipe bodies and re-solve blind.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each lab header carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation.

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `./scripts/run-lab.sh XX-YY` — expect **green** on the reference
3. Study the code + comments — predict each line
4. Wipe method bodies (keep signatures + `main` tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

## Session 1 — ~60–90 min

```bash
cd java
./scripts/run-lab.sh 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-jvm-basics/LESSON.md`
3. Study `00-01` and `00-02` — run green, then wipe & rebuild at least one lab blind
4. Check boxes in `progress/TRACK.md` only when you can teach the lab

## Path

```
00–08   language / JVM floor
09–11   SOLID / patterns / XP
12–15   PRODUCTION HARDCORE ← failures, build, security, delivery
projects/  proof
```

## Coach prompts

- “I failed 00-01 — draw the equals/hashCode contract the test enforces.”
- “Map 12-01 retry budget onto a flaky HTTP client.”
- “Drill: checked vs unchecked for parse-not-found.”
- “Why is unbounded `newCachedThreadPool` a production incident?”
- “Review my public API before publishing a jar.”

## Next action

Open `00-jvm-basics/src/Lab00_01_EqualsHash.java`, run the lab green, then wipe the bodies and re-solve without scrolling.
