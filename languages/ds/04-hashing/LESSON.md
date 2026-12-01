# 04 — Hashing

Expected O(1) lookup changes algorithm design. Know collision reality and when to use `BTreeMap`.

## Patterns

- Frequency counting
- Two-sum / complement map
- Group anagrams (sorted key or letter counts)
- Rolling hash (Rabin–Karp) for substring search

## Rust

- `HashMap`/`HashSet` from `std::collections`
- Custom `Hash` + `Eq` for keys
- SipHash is DoS-resistant; FxHash for trusted inputs in hot paths

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
