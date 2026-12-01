# 01 — Arrays & Strings

Contiguous memory is the default weapon. Most interview/contest “array” problems are pointer games on a `Vec`/`&[T]`.

## Patterns

1. **Two pointers** — sorted pair sum, partition, reverse in-place
2. **Sliding window** — longest/shortest subarray with constraint
3. **Prefix sums** — range sum in O(1) after O(n) preprocess
4. **In-place partition** — Dutch national flag / move zeros

## Rust notes

- Prefer `&[T]` / `&mut [T]` over owning when possible
- `windows`, `chunks`, iterators — but know manual indices for algorithms
- Beware integer overflow in prefix sums (`i64` accumulators)

## Checkpoint

1. When does sliding window fail (negative numbers)?
2. Prefix sum for range [l, r] inclusive formula?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
