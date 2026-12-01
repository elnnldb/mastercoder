# Start here

Goal: **hardcore mastery** of Perl as a production programmer — scalars through CPAN packaging, taint, IPC, and library delivery.

This track is **Learn-The-Hard-Way**: study **filled labs**, run tests (should be green), then **HARD MODE** — wipe bodies and re-solve blind.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each lab carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation (no empty TODOs).

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `./scripts/run-lab.sh 00-01` — expect **green**
3. Study the code + comments — predict each line
4. Wipe subroutine bodies (keep signatures + tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

## Session 1 — ~60–90 min

```bash
cd perl
make lab ID=00-01
make lab ID=00-02
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-basics/LESSON.md`
3. Study both labs — run green, then wipe & rebuild at least one blind
4. Check boxes in `progress/TRACK.md` only when you can teach the lab

## Path

```
00–07   language floor (basics → concurrency/IPC)
08–10   SOLID / patterns / XP
11–14   PRODUCTION HARDCORE ← failures, CPAN, security, delivery
projects/  proof
```

## Next action

Open `00-basics/lab_00_01_scalars_context.pl`, run green, then wipe bodies and re-solve without scrolling.
