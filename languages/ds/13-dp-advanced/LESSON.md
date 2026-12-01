# 13 — Dynamic Programming II

Hard mode: state includes subsets, intervals, or digit prefixes. Draw the state. If you cannot name it, you cannot code it — and interviewers will ask. In systems (scheduling, TSP-style routing sketches), wrong state explodes memory as 2ⁿ·n.

## Families

- **Interval DP**: burst balloons / matrix chain — enumerate split `k`
- **Bitmask DP**: TSP-style `dp[mask][i]`
- **Digit DP**: count numbers ≤ R with property; tight flag

## Diagram

```text
Interval DP (len↑):
  for len = 2..n:
    for l = 0..n-len:
      r = l+len-1
      for k in (l,r):  merge(l,k,r)
  [l····k····r]

Bitmask TSP:
  mask = visited set; i = current city
  dp[mask][i] = min over j∈mask, j≠i:
                dp[mask\{i}][j] + cost(j→i)
  bits: 1011 → cities {0,1,3}

Digit DP:
  digits of R: d[0..L)
  pos, tight, (other state…)
  tight=1 ⇒ next digit ≤ d[pos]
```

## Labs

- `lab_13_01_interval` — split-point interval DP
- `lab_13_02_bitmask` — subset DP
- `lab_13_03_digit_dp` — count with digit constraints

```bash
cargo lab 13-01
```

## Checkpoint

1. Why must interval DP iterate by increasing length?
2. Bitmask: what is the space of `dp[mask][i]` for n cities?
3. Digit DP: what does the `tight` flag prevent?
4. When is bitmask DP acceptable vs exponential death?
5. How do you reconstruct an optimal split sequence from interval DP?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
