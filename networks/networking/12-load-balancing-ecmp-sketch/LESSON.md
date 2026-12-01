# 12 — ECMP / LB sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Unstable ECMP hashing reshuffles mid-flow and breaks TCP; naive RR ignores capacity and overloads the small pods — both show up as “flaky” latency under otherwise healthy backends.

## Mental model

- ECMP: hash a **5-tuple** (sip, dip, sport, dport, proto) → pick next-hop; same flow → same path.
- Weighted RR: larger weights get proportionally more picks (smooth WRR sketch).
- Sketches are deterministic teaching façades, not hardware ECMP ASICs.

## Diagram

```text
  flow (sip,dip,sp,dp,proto)
           │
           ▼ hash
        h % N  ──► next-hop i

  Weighted RR (2 hops, weights 5 and 1):
  picks ≈ 5 : 1 over a cycle
  [A A A A A B] [A A A A A B] …
```

## Labs

- `lab_12_01_ecmp_hash.c` — stable 5-tuple hash + mod N
- `lab_12_02_weighted_rr.c` — smooth weighted round-robin pick

```bash
make lab ID=12-01
```

## Explanation

- Identical 5-tuples must hash identically; change one port → different bucket.
- WRR advances `cur += weight`, picks max `cur`, then subtracts total weight.
- Real L4LBs add health, consistent hashing, and connection tracking — out of scope.

## Common Mistakes

- Hashing only dst IP (cross-flow collision / poor spread).
- Using non-stable hashes that change across restarts mid-incident.
- Equal RR on unequal backends.

## Checkpoint

1. Why hash the 5-tuple instead of a single address?
2. What property must hold for mid-flow ECMP stability?
3. Idea behind weighted RR?
4. In the lab, what ratio do weights `{5,1}` produce over 6 picks?
5. What breaks if the hash changes when a member set is resized carelessly?

## Standards

- **PRIMARY:** RFC 2992 (ECMP analysis); industry LB practice
- See also track [REFERENCES.md](../REFERENCES.md)
