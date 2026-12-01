# 04 — Hashing

Expected O(1) lookup changes algorithm design. Know collision reality and when to use `BTreeMap`. In prod, hostile keys can DoS a naïve hash; in interviews, missing the complement-map pattern is the classic two-sum fail.

## Patterns

- Frequency counting
- Two-sum / complement map
- Group anagrams (sorted key or letter counts)
- Rolling hash (Rabin–Karp) for substring search

## Diagram

```text
Two-sum map:
  need = target - x
  seen:  x → index
  [2,7,11,15] t=9 → at 7, need 2 ∈ seen

Anagram key:
  "eat","tea","ate" → sorted "aet" → one bucket

Rolling hash (base B, mod M):
  H(s[i..i+m)) = H<<1  − s[i]*B^{m-1}  + s[i+m]
                 (mod M; always verify collisions)
```

## Labs

- `lab_04_01_two_sum` — unsorted complement map
- `lab_04_02_anagrams` — group by canonical key
- `lab_04_03_rolling_hash` — Rabin–Karp style search

```bash
cargo lab 04-01
```

## Rust notes

- `HashMap`/`HashSet` from `std::collections`
- Custom `Hash` + `Eq` for keys
- SipHash is DoS-resistant; FxHash for trusted inputs in hot paths

## Checkpoint

1. What does “expected O(1)” assume, and when does it degrade?
2. Two-sum: why store value→index while scanning once?
3. Anagrams: sorted string vs count array — tradeoffs?
4. Why must rolling-hash matches be verified?
5. When prefer `BTreeMap` over `HashMap`?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
