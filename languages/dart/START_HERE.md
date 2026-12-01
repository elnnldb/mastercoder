# Start here

Goal: **hardcore mastery** of Dart as a programmer — null safety through isolates/FFI, SOLID, patterns, FP, XP, production failures, security, and package delivery.

This track is **Learn-The-Hard-Way**: study **filled labs**, run tests (should be green), then **HARD MODE** — wipe bodies and re-solve blind.

UI / multiplatform shipping: [`../../mobile/flutter`](../../mobile/flutter/) (do Dart first).

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Each Dart lab header carries **WHY** / **WORKED EXAMPLE** / **HARD MODE**, plus a complete implementation (no `UnimplementedError` left as the point of the exercise).

**Protocol (non-negotiable):**

1. Read `LESSON.md`
2. Run `./scripts/run-lab.sh XX-YY` — expect **green** on the reference
3. Study the code + comments — predict each line
4. Wipe function bodies (keep signatures + tests)
5. Reimplement blind until green; explain aloud
6. 48h later: HARD MODE redo

Reading alone ≠ mastery. Inventing from empty stubs without a worked example ≠ efficient hardcore. **Hardcore = example → understanding → deletion → reconstruction.**

## Session 1 — ~60–90 min

```bash
cd languages/dart
./scripts/run-lab.sh 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md` (incl. LTHW alignment)
2. Read `00-null-safety/LESSON.md`
3. Study `00-01` … `00-04` — run green, then wipe & rebuild at least one lab blind
4. Check boxes in `progress/TRACK.md` only when you can teach the lab

## Path

```
00–09   language floor (null → FFI/codegen)
10–14   libraries / SOLID / patterns / FP / XP
15–19   PRODUCTION HARDCORE ← failures, pub, security, publish, observability
projects/  proof (incl. publish-package)
```

## Coach prompts

- “I failed 00-01 — draw the promotion flow the test enforces.”
- “Map 15-01 cancellation onto a StreamSubscription cancel.”
- “Drill: Exception vs Error for parse-not-found.”
- “Why is unbounded Isolate.spawn a production incident?”
- “Review my export barrel before `dart pub publish --dry-run`.”
- “Do I need mirrors here? Argue YAGNI / codegen alternative.”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-null-safety/lib/lab_00_01_sound_null.dart`, run the lab green, then wipe the bodies and re-solve without scrolling.
