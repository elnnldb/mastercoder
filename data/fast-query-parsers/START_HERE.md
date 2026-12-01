# Start here

Goal: **hardcore mastery** of **fast efficient lossless string & custom query
parsing** — zero-copy spans, streaming NeedMore, JQL/SQL-like subsets, CSV/JSON
Pointer fidelity — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable**. Full SQL engines, production Jira JQL, and
nightly-only SIMD are industry follow-ons — labs use portable sketches with
**exact fidelity claims** where stated.

**Fidelity:** reject > silent truncate; NeedMore ≠ data loss; round-trip only
for documented subsets.

## Session 1

```bash
cd mastercoder/data/fast-query-parsers
make lab 00-01
# or: cargo test -p m00_parser_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-parser-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → spans → lexer → streaming → JSON Pointer
05–09   CSV → SQL AST → binds → JQL ops → precedence
10–14   normalize → diagnostics → oracle → caps → SIMD skip sketch
15–16   arena AST → delivery bench/correctness gate
projects/  proof
```

## Next action

Open `00-parser-mindset/src/lab_00_01_lossy_vs_lossless.rs`, run `make lab 00-01`, blank and rebuild.
