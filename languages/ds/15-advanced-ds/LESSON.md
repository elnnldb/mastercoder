# 15 — Advanced Data Structures

When arrays/hashmaps are not enough: prefix trees and range structures. Autocomplete, leaderboards, and range analytics need O(log n) updates — interviews probe Fenwick vs segtree tradeoffs; prod pays when you rebuild O(n) prefixes on every write.

## Trie

Insert/search/prefix O(L). Autocomplete, word break helper.

## Fenwick (BIT)

Prefix sums with point updates: O(log n).

## Segment tree

Range query + point/range update; flexible merge (sum/min/gcd).

Build intuition with sum queries first.

## Diagram

```text
Trie ("cat","car"):
      root
       c
       a
      / \
     t   r
    end end

Fenwick index i covers (i - lsb(i), i]:
  i=12 (1100): lsb=4 → covers (8,12]
  update: i += lsb(i); query: i -= lsb(i)

Segtree (sum) over [1..4]:
           [1,4]=10
         /          \
     [1,2]=3      [3,4]=7
     /    \        /    \
   [1]1  [2]2   [3]3  [4]4
```

## Labs

- `lab_15_01_trie` — insert / search / prefix
- `lab_15_02_fenwick` — point update + prefix
- `lab_15_03_segtree` — range query structure

```bash
cargo lab 15-01
```

## Checkpoint

1. Trie vs HashMap of words — when does Trie win?
2. Fenwick: what does `i & -i` (lsb) represent?
3. When do you need a segtree instead of Fenwick?
4. How do you answer range sum [l,r] with prefix structure?
5. Lazy propagation: what problem does it solve?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
