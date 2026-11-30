# Start here

Goal: **hardcore mastery** of Python as a production programmer — data model through packaging, security, and library delivery.

This track is **Learn-The-Hard-Way**: study **filled labs**, run tests (should be green), then **HARD MODE** — wipe bodies and re-solve blind.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each lab carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation (no empty TODOs).

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `make lab 00` or `./scripts/run-lab.sh 00-01` — expect **green**
3. Study the code + comments — predict each line
4. Wipe function bodies (keep signatures + tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

## Session 1 — ~60–90 min

```bash
cd python
python3 -m venv .venv && source .venv/bin/activate
pip install pytest pytest-asyncio
make lab 00
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-data-model/LESSON.md`
3. Study both labs — run green, then wipe & rebuild at least one blind
4. Check boxes in `progress/TRACK.md` only when you can teach the lab

## Path

```
00–07   language floor (data model → descriptors → errors)
08–11   SOLID / patterns / FP / XP
12–15   PRODUCTION HARDCORE ← failures, packaging, security, delivery
16–19   observability, property/fuzz, config/flags, asyncio shutdown
projects/  proof
```

## Next action

Open `00-data-model/lab_00_01_equality_hash.py`, run green, then wipe bodies and re-solve without scrolling.
