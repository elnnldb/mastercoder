# Hardcore programmer alignment (DSA / Rust)

Not “memorize 100 LeetCode patterns.” **Become dangerous with algorithms and data structures in Rust** — complexity, proofs, memory, and production-shaped structures.

## How the pieces fit

```
00 complexity ──► 01 arrays ──► 03 stacks ──► 04 hashing
         │              │
         └──── 02 lists ┘
                  │
05 backtrack ──► 06 sort ──► 07 binary search
                  │
         08 trees ──► 09 heaps
                  │
         10 BFS/DFS ──► 11 shortest / MST / UF
                  │
         12 DP ──► 13 DP hard ──► 14 greedy
                  │
         15 trie/BIT/segtree ──► 16 strings
                  │
         17 math/bits ──► 18 systems (LRU, limiter)
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Complexity | 00 | Name Θ/O and justify; amortized story for Vec |
| Arrays / strings | 01, 16 | Window + prefix without off-by-one |
| Linked structures | 02, 18 | Rewire with ownership; arena/index when needed |
| Stack / queue / heap | 03, 09 | Monotonic + PQ patterns on sight |
| Hashing | 04 | Expected O(1) assumptions + rolling hash verify |
| Search | 05, 07 | Backtracking prune; monotonic predicate BS |
| Sorting | 06 | Implement merge/quick; know stability |
| Trees | 08 | Traversal + BST bounds + LCA |
| Graphs | 10–11 | Model → algo; Dijkstra vs BF; UF almost-O(1) |
| DP | 12–13 | State sentence before code; interval/bitmask/digit |
| Greedy | 14 | Exchange / counterexample instinct |
| Advanced DS | 15 | Trie / Fenwick / segtree from scratch |
| Math | 17 | GCD, modpow, bits, sieve |
| Systems DSA | 18 | LRU O(1), token bucket, UF merge apps |

## Rust-specific expert habits

| Habit | Why |
|-------|-----|
| Prefer `Vec` / slices | Cache locality beats pointer chasing |
| `Option<Box<Node>>` for teaching lists/trees | Ownership makes rewiring explicit |
| Index arenas for graphs of nodes | Avoids `Rc`/`RefCell` spaghetti |
| `i64` accumulators | Prefix sums and distances overflow `i32` |
| `todo!()` → tests red → implement | Same XP loop as TDD |

## Contest → production bridge

| Contest idea | Production cousin | Module |
|--------------|-------------------|--------|
| Sliding window | Stream aggregates | 01 |
| Dijkstra | Routing / latency graphs | 11 |
| Trie | Autocomplete / routing tables | 15 |
| Fenwick / segtree | Analytics range queries | 15 |
| LRU | CDN / app caches | 18 |
| Token bucket | API rate limits | 18 |
| Union-Find | Account merge / clustering | 11, 18 |

## Capstones

`pathfinder` · `text-search` · `cache-engine` · `range-query` · `contest-arena` · **`algo-bench`**

## Definition of expert

Teach checkpoint questions aloud, all labs green, ≥3 capstones with tests + `NOTES.md` — including one of `pathfinder` / `range-query` / `cache-engine`, plus complexity commentary in `algo-bench` or `contest-arena`.
