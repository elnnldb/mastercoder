# 17 — Math & Bit Twiddling

Number theory + bits show up in contests and systems (flags, masks, popcount). Wrong modpow or silent overflow breaks crypto-adjacent checks and feature flags; IEEE 754 edges matter whenever labs touch floats. Interviews love `n&(n-1)` fluency.

## Must-have

- Euclid GCD / Extended GCD
- Modular multiply & pow
- `n & (n-1)` clear lowest set bit
- Popcount, bit reverse tricks
- Sieve of Eratosthenes

## Diagram

```text
Euclid:
  gcd(a,b) = gcd(b, a mod b) → … → gcd(d,0)=d

Modpow (binary exponentiation):
  x^13 = x^(1101₂) = x^8 · x^4 · x^1
  sq: x → x² → x⁴ → x⁸ …; multiply when bit set

Bits:
  n:       … 1 0 1 1 0 0
  n-1:     … 1 0 1 0 1 1
  n&(n-1): … 1 0 1 0 0 0   ← cleared lowest 1

Sieve mark:
  2 → 4,6,8,10…
  3 → 9,12,15…   (start at p²)
```

## Labs

- `lab_17_01_number_theory` — GCD / modpow family
- `lab_17_02_bits` — masks & popcount tricks
- `lab_17_03_sieve` — Eratosthenes primes

```bash
cargo lab 17-01
```

## Rust notes

- Prefer wrapping/`checked_*` consciously; mod arithmetic often uses `u64`/`u128`
- `count_ones`, trailing/leading zeros are intrinsics — still know the bit identities

## Checkpoint

1. Why does Euclid terminate with the correct GCD?
2. Modpow: complexity in terms of bit-length of the exponent?
3. What does `n & (n-1)` clear, and how do you isolate the lowest set bit?
4. Sieve: why start inner loop at `p*p`?
5. Name one IEEE 754 pitfall when comparing floats after arithmetic.

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
