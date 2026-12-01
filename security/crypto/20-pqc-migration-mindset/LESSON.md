> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.


# 20 — Post-quantum migration mindset

PQC hardcore work in production is **inventory + hybrid policy + fail-closed allowlists**, not DIY lattice math. This module models migration gates; NIST algorithms are referenced, not reimplemented.

## Mental model

**Classical** ECC/RSA suites remain until hybrid or PQC suites are approved in policy. **Hybrid** requires both classical and PQC halves to succeed. Unknown suite IDs fail closed.

## Diagram

```text
  Client hello suites[] ──► policy gate
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
          classical        hybrid            pqc
          only OK          both halves     allowlist
                              │               │
                              └──────► accept / reject

  Inventory: every TLS terminator + VPN + code-sign path listed
```

## Labs

- `20-01` — Migration mode + suite allowlist gate
- `20-02` — Inventory completeness checklist

```bash
./scripts/run-lab.sh 20-01
```

## Common Mistakes

Rolling DIY Kyber; enabling PQC without inventory; hybrid that accepts if either half works; forgetting non-TLS code-sign/VPN paths.

## Checkpoint

1. What does hybrid require that classical-only does not?
2. Why fail closed on unknown suite IDs?
3. Which systems beyond TLS need PQC inventory?
4. Why is this module policy-IR instead of primitives?

## Standards

- **PRIMARY:** NIST PQC selections (ML-KEM / ML-DSA) — reference only; **RFCs** for hybrid TLS drafts as evolving
- See also track [REFERENCES.md](../REFERENCES.md)
