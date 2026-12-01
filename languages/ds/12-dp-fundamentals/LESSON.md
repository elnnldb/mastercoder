# 12 — Dynamic Programming I

DP = recursion + memo / tabulation on overlapping subproblems + optimal substructure. Without a clear state, you either recompute exponentially or memoize the wrong key — classic interview wipeout and a real cost in pricing/inventory optimizers.

## Ritual

1. Define state `dp[...]` meaning in one sentence
2. Transition
3. Base cases
4. Dimension order / rolling arrays
5. Reconstruct answer if needed

## Classics

Climbing stairs, house robber, 0/1 knapsack, coin change, LCS, LIS (n log n), unique paths.

## Diagram

```text
1D (house robber):
  dp[i] = max(dp[i-1], dp[i-2] + a[i])
  i: 0  1  2  3  4
     ·  ·  ·  ·  · → fill left→right

0/1 knapsack:
  dp[i][w] = max( skip: dp[i-1][w],
                  take: dp[i-1][w-wi] + vi )  if w≥wi
  items ↓  capacity →

LCS:
     ""  b  a  t
  ""  0  0  0  0
  a   0  0  1  1
  b   0  1  1  1
  c   0  1  1  1
```

## Labs

- `lab_12_01_one_dim` — classic 1D transitions
- `lab_12_02_knapsack_lcs` — 0/1 knapsack & LCS
- `lab_12_03_lis` — LIS (incl. n log n idea)

```bash
cargo lab 12-01
```

## Checkpoint

1. Name overlapping subproblems vs optimal substructure in one example each.
2. When can you compress knapsack to 1D, and in which weight iteration order?
3. Coin change: unbounded vs 0/1 — how does the loop order differ?
4. LIS n log n: what does the tails array represent?
5. Memo vs tabulation — when does top-down win?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
