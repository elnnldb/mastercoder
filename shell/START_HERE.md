# Start here

Goal: **hardcore mastery** of Bash / POSIX shell as a production operator — quoting through idempotent ops, signals, safe find/xargs, and delivery.

This track is **Learn-The-Hard-Way**: study **filled labs**, run tests (should be green), then **HARD MODE** — wipe bodies and re-solve blind.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each lab carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation (no empty TODOs).

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `./scripts/run-lab.sh 00-01` — expect **green**
3. Study the code + comments — predict each line
4. Wipe function bodies (keep signatures + tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

## Session 1 — ~60–90 min

```bash
# macOS ships Bash 3.2 — install 4+ first:
#   brew install bash
cd shell
make lab ID=00-01
make lab ID=00-02
```

## Path

```
00–08   language floor (POSIX → set -euo pipefail)
09–10   architecture / XP
11–13   PRODUCTION HARDCORE ← ops, security, packaging
projects/  proof
```

## Next action

Open `00-basics-posix/lab_00_01_vars_exit.sh`, run green, then wipe and re-solve blind.
