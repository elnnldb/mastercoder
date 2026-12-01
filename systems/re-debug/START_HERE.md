# Start here

Goal: **hardcore mastery** of reverse engineering & debugging (educational) — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/re-debug
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-debug-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   mindset → asserts → debugger → backtrace
04–08   symbols → ABI → disasm → static/dynamic → strace sketch
09–12   heap detect → races → journal → bisect
13–15   triage → safe scope → strip/delivery
projects/  proof
```

Companion (attach / Valgrind / dumps / ASan): [`../runtime-debug/`](../runtime-debug/).

## Next action

Open `00-debug-mindset/lab_00_01_repro_minimize.c`, run `make lab ID=00-01`, blank and rebuild.
