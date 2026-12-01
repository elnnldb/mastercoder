# Capstones

Do these after modules 00–11 at minimum (DP/advanced DS projects need 12–15). Each should be a crate under this folder with its own tests and a short `NOTES.md`.

## 1. pathfinder

Graph engine:

- Undirected/directed weighted graphs (adj list)
- BFS (unweighted), Dijkstra, optional A* sketch
- MST (Kruskal + Union-Find)
- Path reconstruction

Prove with unit tests on known fixtures (grid maze + random dense graph smoke test).

## 2. text-search

- Trie insert/search/autocomplete prefix
- KMP multi-pattern or Z-based search
- Optional: simple inverted index over docs

## 3. cache-engine

- LRU (required) + LFU (stretch)
- Capacity eviction tests
- Document complexity of `get`/`put` in `NOTES.md`

## 4. range-query

Library API:

- Fenwick point-update / range-sum
- Segment tree range-sum + point update (stretch: range add + lazy)

## 5. contest-arena

10 mixed problems (your pick) spanning DP, graphs, strings — each with tests. Track time-to-green.

## 6. algo-bench

Criterion (or simple `Instant`) benches comparing your sort/heap/Dijkstra vs `std` equivalents. Write `BEFORE_AFTER.md` with numbers.

## Definition of expert

Teach checkpoint questions, all module labs green, ≥3 capstones with tests — including **`pathfinder`** or `range-query` or `cache-engine`, plus complexity write-up.
