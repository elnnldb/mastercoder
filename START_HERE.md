# Start here

Goal: **hardcore mastery** of JavaScript, TypeScript, and React as a programmer — including SOLID, OOP, patterns, FP, XP, errors/logging, and compilation/WASM.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1 — ~60–90 min

```bash
cd jsmaster
npm install
npm run lab -- 00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-js-core/LESSON.md`
3. Implement `00-01` … `00-06` until green
4. Check boxes in `progress/TRACK.md`

## Path

```
00–08   language + React floor (+ 04-04 portal/Suspense)
09–14   SOLID / patterns / FP / XP / errors / WASM
15–19   PRODUCTION HARDCORE + platform (Intl/IDB/hydration)
projects/  proof (incl. publish-kit) — see dependency table in projects/README.md
```

`npm run check` must stay typecheck-green. Labs fail until you solve them (`npm run lab -- XX-YY`).

## Coach prompts

- “I failed 09-01 — what SOLID smell is the test enforcing?”
- “Map 15-01 stale guard onto ArchivePage / UserCard effects”
- “Drill: throw vs Result for scan-not-found”
- “Why is dual package hazard bad for a React component library?”
- “Review my package.json exports before npm pack”
- “Do I need WASM for HTML report parsing? Argue YAGNI”


No full solutions until you have a failing attempt + hypothesis.

## Next action

Open `00-js-core/labs/00-01-closures.ts` and replace every `TODO`.
