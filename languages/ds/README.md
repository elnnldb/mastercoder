# DS Master — hardcore Data Structures & Algorithms in Rust

Become **dangerous with DSA in Rust**: complexity proofs, cache-aware structures, graphs, DP, strings, and production structures (LRU, rate limits) — studied as complete examples, then rebuilt blind.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md) ← **read this**
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md) (CLRS, IEEE 754, algorithm sources)

## How to use this

1. One module at a time. Labs ship with **filled, annotated solutions** (examples + explanations).
2. `LESSON.md` → read lab WHY/EXAMPLE → `cargo lab XX-YY` (green) → **delete bodies** → rebuild.
3. Track in `progress/TRACK.md`. Blind redo after 48h.
4. Capstones prove expert level.

```bash
cd dsmaster
cargo lab 00-01
cargo test --workspace          # all labs (expect red until you implement)
cargo check-all                 # typecheck / compile tests only
```

## Curriculum map

### A — Foundations & linear structures

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Complexity](./00-complexity/) | Big-O, amortized analysis, ownership cost of DS |
| 01 | [Arrays & Strings](./01-arrays-strings/) | Two pointers, sliding window, prefix sums |
| 02 | [Linked Lists](./02-linked-lists/) | Reverse, cycle, merge (`Box`/`Option`) |
| 03 | [Stacks & Queues](./03-stacks-queues/) | Min-stack, monotonic stack, ring buffer |
| 04 | [Hashing](./04-hashing/) | HashMap patterns, anagrams, rolling hash |

### B — Search, trees, graphs

| # | Module | Outcome |
|---|--------|---------|
| 05 | [Recursion & Backtracking](./05-recursion-backtracking/) | Subsets, permutations, N-Queens |
| 06 | [Sorting](./06-sorting/) | Merge / quick / counting — implement, don't only call |
| 07 | [Binary Search](./07-binary-search/) | Bounds, search-on-answer, rotated array |
| 08 | [Trees & BST](./08-trees/) | Traversals, validate BST, LCA |
| 09 | [Heaps](./09-heaps/) | Binary heap, top-k, running median |
| 10 | [Graphs BFS/DFS](./10-graphs-bfs-dfs/) | Components, topo sort, bipartite |
| 11 | [Shortest Paths & MST](./11-shortest-paths-mst/) | Dijkstra, Bellman-Ford, Union-Find, Kruskal |

### C — Hardcore algorithms & systems

| # | Module | Outcome |
|---|--------|---------|
| 12 | [DP Fundamentals](./12-dp-fundamentals/) | 1D DP, knapsack, LCS, LIS |
| 13 | [DP Advanced](./13-dp-advanced/) | Interval, bitmask, digit DP |
| 14 | [Greedy](./14-greedy/) | Intervals, jumps, gas station |
| 15 | [Advanced DS](./15-advanced-ds/) | Trie, Fenwick, Segment tree |
| 16 | [String Algorithms](./16-string-algorithms/) | KMP, Z-algorithm, palindromes |
| 17 | [Math & Bits](./17-math-bit/) | GCD, modpow, bit tricks, sieve |
| 18 | [Systems DSA](./18-systems-dsa/) | LRU, token bucket, UF applications |

## Capstones

| Project | Proves |
|---------|--------|
| `pathfinder` | Graph engine (BFS/Dijkstra/MST) |
| `text-search` | Trie + KMP / indexing |
| `cache-engine` | LRU/LFU with complexity notes |
| `range-query` | Fenwick + Segment tree library |
| `contest-arena` | Mixed hard problem set |
| `algo-bench` | Criterion benches vs `std` |

## Rules

- State complexity **before** coding. Prove or give exchange argument for greedy.
- Prefer contiguous memory (`Vec`) unless topology demands otherwise.
- Tests define the contract — don't weaken them; fix your invariants.
- Re-implement classics once; then you may use `std` with understanding.
- Capstones need tests + a short `NOTES.md` (complexity + failure modes).
