# 00 — Complexity & Rust DSA Floor

If you cannot state time/space bounds and *why*, you do not own the algorithm. In prod, a “works on my laptop” O(n²) path becomes an outage at 10× traffic; in interviews, vague Big-O is an instant soft fail. Rust makes costs explicit via ownership and allocation.

## Mental model

```
Problem → Model (ADTs) → Algorithm → Complexity proof → Rust implementation
```

## 1. Asymptotic notation

- Big-O = upper bound (worst-case unless said otherwise)
- Θ = tight; Ω = lower bound
- Drop constants and lower-order terms: `3n² + 100n` → `O(n²)`
- Compare families: `O(1) < O(log n) < O(n) < O(n log n) < O(n²) < O(2ⁿ)`

## 2. Amortized analysis

- Array `push` is amortized `O(1)` despite occasional `O(n)` realloc
- Accounting / potential methods justify “cheap on average”
- Rust `Vec`: capacity doubling; `reserve` vs grow-on-demand

## 3. Ownership & DS cost

| Structure | Contiguous? | Cache | Typical ops |
|-----------|-------------|-------|-------------|
| `Vec<T>` | yes | excellent | random access `O(1)`, push amortized `O(1)` |
| `VecDeque` | ring | good | ends `O(1)` |
| `LinkedList` | no | poor | splice `O(1)` if you have cursor; usually avoid |
| `HashMap` | buckets | ok | expected `O(1)` |
| `BTreeMap` | nodes | ok | `O(log n)` ordered |

**Expert habit:** prefer contiguous memory unless topology demands pointers.

## 4. Recurrence cheat sheet

- Master theorem intuition for divide-and-conquer
- `T(n) = T(n/2) + O(1)` → `O(log n)`
- `T(n) = 2T(n/2) + O(n)` → `O(n log n)`

## Diagram

```text
              T(n) = 2T(n/2) + Θ(n)
                     ┌── n ──┐
                   n/2      n/2
                  / \      / \
               n/4  n/4  n/4  n/4
                 … levels ≈ log n …
  cost/level ≈ n  →  total ≈ n · log n

Vec growth (amortized):
  cap: 1 → 2 → 4 → 8 → 16
  cost: 1    2    4    8   16   (sum ≈ 2n → O(1)/push)
```

## Labs

- `lab_00_01_big_o` — classify growth families
- `lab_00_02_amortized` — Vec doubling accounting
- `lab_00_03_ownership_cost` — pick structure by op profile

```bash
cargo lab 00-01
```

## Checkpoint questions

1. Why is `Vec` push amortized O(1), not worst-case O(1)?
2. When is `LinkedList` the right choice in Rust?
3. What does “expected O(1)” for HashMap assume?
4. How would you justify Θ(n log n) for mergesort from the recurrence tree above?
5. In a latency SLO, when does amortized analysis *not* protect you (tail spikes)?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
