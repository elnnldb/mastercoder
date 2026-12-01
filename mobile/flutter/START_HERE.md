# Start here

Goal: **hardcore mastery** of Flutter as a programmer — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)  
Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

Language floor: [`../../languages/dart`](../../languages/dart/) first (null safety → isolates/FFI).

## How this track teaches

Labs are **complete worked examples**, not empty stubs. Each `lab_*.dart` has:

1. **WHY** — production stakes (stale async, rebuild storms, wrong platform UX, …)
2. **WORKED EXAMPLE** — concrete behavior / finders the tests expect
3. **HARD MODE** — wipe & re-implement blind in 48h
4. A **full implementation** that already passes the tests
5. Inline comments on Flutter rules (`mounted`, `const`, keys, `dispose`)

**Your job is not to invent from `UnimplementedError`.** Your job is to:

1. Read `LESSON.md` (Do This → Checkpoint)
2. Read the lab top-to-bottom — predict what each line does
3. Run `./scripts/run-lab.sh XX-YY` → green (reference)
4. Cover the impl and re-type it from memory (or explain aloud)
5. Break it on purpose — drop `mounted`, recreate Future in build — feel the failure
6. Re-do blind after 48h; check `progress/TRACK.md`

## Session 1 — ~60–90 min

```bash
cd mobile/flutter
./scripts/run-lab.sh 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md` + `LEARN_THE_HARD_WAY.md`
2. Read `00-widget-tree/LESSON.md`
3. Study `00-01` … `00-03` — run green, then blank and rebuild
4. Check boxes in `progress/TRACK.md` only when you can explain

## Path

```
00–08   Flutter floor (tree → expert UI patterns)
09–12   state architecture / SOLID / patterns / XP
13–19   PLATFORM + PRODUCTION HARDCORE (channels, adaptive, ship, security, plugins)
projects/  proof — see dependency table in projects/README.md
```

Written katas (`.md` labs) include completed `## Answers` — study them, then rewrite from memory.

Flutter SDK is required for floor labs (00–08, 14, 15):
`flutter --version` then `cd 00-widget-tree && flutter pub get && ../../scripts/run-lab.sh 00-01`.

Modules 09–13 and 16–19 are mostly pure Dart (`dart pub get` / `dart test`) except where noted.

## Coach prompts

- “I blanked 00-01 — what is the Element’s job vs the Widget’s?”
- “Map 15-01 stale guard onto a route that pops mid-fetch”
- “Why does FutureBuilder recreate the Future every build?”
- “HTML vs Canvaskit vs Wasm — pick for an internal dashboard”
- “Review my federated plugin layout before pub publish”
- “Do I need Riverpod for this screen? Argue YAGNI”

After studying the reference, blank the bodies and rebuild — that is the hard way.

## Next action

Open `00-widget-tree/lib/lab_00_01_widget_element_render.dart`, read the **WHY / WORKED EXAMPLE / HARD MODE** header + impl, run `./scripts/run-lab.sh 00-01`, then blank and rebuild.
