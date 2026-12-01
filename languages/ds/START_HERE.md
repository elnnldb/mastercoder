# Start here

Goal: **hardcore mastery** of data structures and algorithms in Rust — not “call `.sort()`”, but own the invariants, complexity, and memory layout.

**Method:** [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md) — every lab is a **complete example + explanation**. You study it, then blank it and rebuild.

Alignment map: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1 — ~60–90 min

```bash
cd dsmaster
rustc --version    # need a recent stable Rust
cargo lab 00-01    # already GREEN — reference solution filled
```

1. Skim `LEARN_THE_HARD_WAY.md` + `HARDCORE_PROGRAMMER.md`
2. Read `00-complexity/LESSON.md`
3. Read `lab_00_01_big_o.rs` — WHY, worked example, implementation comments
4. **Delete the function bodies**, keep signatures + tests, re-implement until green
5. Check boxes in `progress/TRACK.md` only after *your* rebuild

## Path

```
00–04   foundations + linear / hash
05–11   search, trees, heaps, graphs
12–18   DP / greedy / advanced DS / strings / systems
projects/  proof (pathfinder, cache-engine, …)
```

## Coach prompts

- “I failed 07-01 — write the loop invariant for lower_bound”
- “Why is Dijkstra wrong with a negative edge?”
- “Draw the Fenwick index jumps for add(i)”
- “Is my LIS O(n log n) or secretly O(n²)?”
- “LRU: where is the O(1) claim broken in my design?”
- “Exchange argument: why earliest-finish interval scheduling works”

Hard mode = blank the reference, fail, hypothesize, rebuild. Do not weaken tests.

## Next action

Open `00-complexity/src/lab_00_01_big_o.rs`, study the filled example, then erase the bodies and rewrite them yourself.
