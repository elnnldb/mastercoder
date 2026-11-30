# Start here

Goal: **hardcore mastery** of JavaScript, TypeScript, and React — learn the hard way.

## Why everything says `TODO`

Read **[WHY_TODOS.md](./WHY_TODOS.md)** first.

Those are **not** missing author work. Same idea as `todo!("…")` in `rustmaster`.  
**You** replace them. Red tests = normal. Green = you earned it.

## Session 1 — ~60–90 min

```bash
cd jsmaster
npm install
npm run lab -- 00-01   # will FAIL until you implement
```

1. Skim `WHY_TODOS.md` + `HARDCORE_PROGRAMMER.md`
2. Read `00-js-core/LESSON.md`
3. Edit `00-js-core/labs/00-01-closures.ts` — remove every `TODO`
4. `npm run lab -- 00-01` until green
5. Check `progress/TRACK.md` only when you can teach it

## Path

```
00–08   language + React
09–14   SOLID / patterns / FP / XP / errors / WASM
15–19   production + security + platform
projects/  capstones (after deps in projects/README.md)
```

```bash
npm run check      # tsc — must stay green
npm run lab -- XX-YY
npm run progress
```

## Coach prompts

- Failing assertion + your hypothesis (not “give solution”)
- “What SOLID smell is 09-01 enforcing?”
- “Map 15-01 onto my ArchivePage fetch”

## Next action

Open `00-js-core/labs/00-01-closures.ts` and implement `makeCounter`.
