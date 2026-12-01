# Start here

Goal: **hardcore mastery** of Data Systems — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each lab carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation (no empty TODOs).
External systems are **in-process fakes** (queues, brokers, vector stores, PLC images).

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `make lab 00` or `./scripts/run-lab.sh 00-01` — expect **green**
3. Study the code + comments — predict each line
4. Wipe function bodies (keep signatures + tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

## Session 1 — ~60–90 min

```bash
cd data-systems
python3 -m venv .venv && source .venv/bin/activate
pip install pytest pytest-asyncio
make lab 00
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-data-intensive-mindset/LESSON.md`
3. Study both labs — run green, then wipe & rebuild at least one blind
4. Check boxes in `progress/TRACK.md` only when you can teach the lab

## Path

```
00–07 messaging/cache/search floor → 08–13 vectors/HA/sagas → 14–17 observability/ops
projects/  proof
```

## Next action

Open `00-data-intensive-mindset/`, run green, then wipe bodies and re-solve without scrolling.
