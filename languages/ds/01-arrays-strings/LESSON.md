# 01 — Arrays & Strings

Contiguous memory is the default weapon. Most interview/contest “array” problems are pointer games on a `Vec`/`&[T]`. Wrong pattern choice (nested scans vs window) turns a hot path into timeouts; prod telemetry often dies on O(n²) string work at scale.

## Patterns

1. **Two pointers** — sorted pair sum, partition, reverse in-place
2. **Sliding window** — longest/shortest subarray with constraint
3. **Prefix sums** — range sum in O(1) after O(n) preprocess
4. **In-place partition** — Dutch national flag / move zeros

## Diagram

```text
Two pointers (sorted pair):
  [1, 2, 4, 7, 11]  target=9
   L→          ←R
   L++ if sum < t; R-- if sum > t

Sliding window:
  |---window---|
  [a b c d e f g]
       L·······R   expand R; shrink L when constraint breaks

Prefix:
  a[i]     :  2  3  -1  5
  pref[i]  :  0  2   5  4  9
  sum[l..r] = pref[r+1] - pref[l]
```

## Labs

- `lab_01_01_two_pointers` — pair / partition with L,R
- `lab_01_02_sliding_window` — constrained subarray/substring
- `lab_01_03_prefix_sums` — range sums & related tricks

```bash
cargo lab 01-01
```

## Rust notes

- Prefer `&[T]` / `&mut [T]` over owning when possible
- `windows`, `chunks`, iterators — but know manual indices for algorithms
- Beware integer overflow in prefix sums (`i64` accumulators)

## Common mistakes

Treating sliding window as valid when elements can be negative (sum constraint may need different tools); off-by-one on inclusive/exclusive prefix bounds.

## Checkpoint

1. When does sliding window fail (negative numbers)?
2. Prefix sum for range [l, r] inclusive — exact formula on `pref`?
3. Why does two-pointers need sorted (or partition) structure?
4. What breaks if you use `i32` for large prefix accumulators?
5. Dutch-flag: what invariant must hold for the three regions?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
