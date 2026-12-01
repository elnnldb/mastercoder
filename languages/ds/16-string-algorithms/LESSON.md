# 16 — String Algorithms

Linear-time pattern matching beats naive O(nm). Search boxes, log scanners, and DNA-ish motif labs feel this: quadratic match melts under long haystacks; interviews expect π/Z intuition, not only `contains`.

## KMP

Prefix-function π; automaton that never rewinds text pointer wastefully.

## Z-algorithm

Z[i] = LCP of suffix i with whole string. Dual view of π.

## Also know

- Manacher (palindromes)
- Suffix array / SAM (later projects)

## Diagram

```text
Pattern P, π[i] = longest proper prefix that is suffix of P[0..=i]

P: a a b a a b a a
π: 0 1 0 1 2 3 1 2
     mismatch → jump to π[j-1], don't restart j=0

KMP match on T:
  i over T, j over P; on fail j=π[j-1]

Z-box:
  S: a a b a a c a a b
  Z: - 1 0 2 1 0 3 1 0
       Z[i]=LCP(S[i..], S[0..])
```

## Labs

- `lab_16_01_kmp` — prefix function + match
- `lab_16_02_z_algo` — Z-array construction
- `lab_16_03_manacher_lite` — palindrome radii sketch

```bash
cargo lab 16-01
```

## Checkpoint

1. What does π[i] mean, and how does it avoid re-scanning?
2. How do you find all occurrences of P in T with KMP in O(n+m)?
3. Z vs π — one duality sentence?
4. Why is naïve string match O(nm) on repetitive inputs?
5. Manacher: what does the center/radius mirror reuse?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
