# Data Structures & Algorithms — Standards & References

DSA is primarily **textbook + papers**, not IETF RFCs. Cite primary algorithm sources lightly; use IEEE 754 for numeric labs.

| Module | Spec / Standard / Source | Notes |
|--------|--------------------------|-------|
| Track-wide textbook | Cormen, Leiserson, Rivest, Stein — *Introduction to Algorithms* (CLRS) | Authoritative pedagogy for asymptotics & classic algorithms |
| 00 Complexity | CLRS Parts I–II; Knuth TAOCP (optional depth) | Big-O / amortized |
| 01–05 Linear / recursion | CLRS chapters on elementary structures & divide-and-conquer | |
| 04 Hashing | CLRS hashing; universal hashing literature | Expected vs worst-case |
| 06 Sorting | CLRS sorting; original papers as interest (Hoare Quicksort 1961/62) | Stability / lower bounds |
| 07 Binary search | CLRS; Bentley's programming pearls wisdom (practice) | Edge cases on indices |
| 08–09 Trees / heaps | CLRS trees & heaps; AVL (Adelson-Velsky & Landis 1962) cited lightly | |
| 10–11 Graphs | CLRS graph algorithms; Dijkstra 1959; Kruskal/Prim MST | |
| 12–13 DP | CLRS dynamic programming; Bellman foundational DP | |
| 14 Greedy | CLRS greedy algorithms | Exchange arguments |
| 15 Advanced DS | CLRS advanced; papers for Fibonacci heaps / van Emde Boas as optional | |
| 16 Strings | CLRS / Gusfield; Knuth–Morris–Pratt (1977); Boyer–Moore | |
| 17 Math / bit | [IEEE Std 754](https://standards.ieee.org/ieee/754/6210/) floating-point; two's complement machine arithmetic | Numeric edge cases |
| 18 Systems DSA | Production structures (LRU, rate limits) — design docs + CLRS building blocks | Not a single RFC |
| Implementation language | [`rust/REFERENCES.md`](../rust/REFERENCES.md) | Labs are Rust |

**PRIMARY:** CLRS (textbook) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for floating-point numeric work.
