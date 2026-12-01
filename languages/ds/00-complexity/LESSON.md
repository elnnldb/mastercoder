# 00 — Complexity & Rust DSA Floor

If you cannot state time/space bounds and *why*, you do not own the algorithm. Rust makes costs explicit via ownership and allocation.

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

## Lab protocol

Implement `todo!()` bodies. Tests define the contract. Do not change tests unless wrong.

```bash
cargo lab 00-01
```

## Checkpoint questions

1. Why is `Vec` push amortized O(1), not worst-case O(1)?
2. When is `LinkedList` the right choice in Rust?
3. What does “expected O(1)” for HashMap assume?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
