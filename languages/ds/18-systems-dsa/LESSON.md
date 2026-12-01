# 18 — Systems DSA

Structures you ship in services: caches, limiters, connectivity. An incorrect LRU leaks memory or serves stale hot keys; a naïve rate limiter fails open under burst and takes down dependencies. Interviews treat these as “design + DSA” hybrids.

## LRU

HashMap + doubly linked list (in Rust: `HashMap` + index list or `LinkedHashMap` pattern with arenas).

## Rate limiting

Token bucket / sliding window counters.

## Union-Find applications

Connectivity, accounts merge, grid islands — same UF as MST, different story.

## Expert bar

Complexity + correctness under eviction / capacity + API ergonomics.

## Diagram

```text
LRU (map key → node; list MRU←…→LRU):
  get/put moves node to MRU
  over capacity → evict LRU tail
  HashMap: k → idx   list: [MRU]⇄…⇄[LRU]

Token bucket:
  tokens += rate * Δt; cap at burst
  allow if tokens ≥ cost; else reject

UF applications:
  union emails / friend edges / adjacent cells
  find → same component?
```

## Labs

- `lab_18_01_lru` — capacity eviction cache
- `lab_18_02_rate_limiter` — token / window limiter
- `lab_18_03_uf_applications` — connectivity-style UF

```bash
cargo lab 18-01
```

## Rust notes

- Prefer arena/`Vec` + indices over `Rc<RefCell>` for interview-grade LRU
- Time sources: injectable clock beats `Instant::now` in tests

## Checkpoint

1. LRU: which two structures give O(1) get/put with eviction?
2. On `get` hit, what list surgery must happen?
3. Token bucket vs fixed window — one failure mode each under burst?
4. UF “accounts merge”: what is the key you union on?
5. Why inject a clock when testing rate limiters?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
