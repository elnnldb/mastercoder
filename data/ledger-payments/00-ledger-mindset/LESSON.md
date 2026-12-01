**NO real card PAN/CVV storage, no payment fraud kits, no PSP credential theft.**

# 00 — Ledger mindset

## Mental model

Double-entry ledgers keep the books balanced: every posting has equal debits and credits. Payments are state machines on top of journal entries.

## Diagram

```text
  PaymentIntent → authorize → capture
         │
         ▼
  Journal posts (debit/credit) → balances
```

## Labs

- `00-01` / `00-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Happy-path-only logic; unbounded input; confusing façade with live systems.

## Checkpoint

1. What invariant does this module teach?
2. What must fail closed?
3. How does it connect to the next module?
4. What production gate would you add?

## Production depth

Ship with named failure modes, caps/assert gates, and measurable signals — not demo-only paths.

## Standards

- **PRIMARY:** Industry ledger practice; PCI DSS scope awareness (no card data in labs)
- See also track [REFERENCES.md](../REFERENCES.md)
