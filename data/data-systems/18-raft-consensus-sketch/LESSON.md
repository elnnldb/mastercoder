> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.


# 18 — Raft consensus sketch

Consensus is how replicated logs agree under crash faults. Raft’s hardcore core is **terms**, **leader election votes**, and **log matching** — not “run etcd.” This module simulates decision tables on the host.

## Mental model

**Follower/Candidate/Leader** roles flip with terms. A vote is granted only if candidate term is current and log is at least as up-to-date. AppendEntries succeeds only when prevLogIndex/term match.

## Diagram

```text
  Follower ──timeout──► Candidate ──majority──► Leader
       ▲                    │                      │
       └──── higher term ───┴────── higher term ───┘

  vote grant?
    req.term >= currentTerm
    AND (votedFor empty|candidate)
    AND candidate log >= voter log

  append ok?
    log[prevIndex].term == prevTerm
```

## Labs

- `18-01` — Vote grant decision
- `18-02` — Log append consistency check

```bash
./scripts/run-lab.sh 18-01
```

## Common Mistakes

Granting votes on stale terms; skipping log up-to-date check; appending without prevLog match; treating Raft as multi-Paxos math.

## Checkpoint

1. When must a node step down?
2. What makes a candidate log “up-to-date”?
3. Why is prevLogIndex matching mandatory?
4. How does this relate to HA in module 11?

## Standards

- **PRIMARY:** Raft extended paper (Ongaro/Ousterhout); Diego Ongaro PhD thesis
- See also track [REFERENCES.md](../REFERENCES.md)
