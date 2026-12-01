**No phishing kits, no session-hijack tutorials, no bypass of real sites.**

# 00 — Web2 platform mindset

## Mental model

Browser ↔ origin ↔ CDN ↔ app ↔ data. Trust boundaries and cookies dominate.

## Diagram

```text
browser → CDN/edge → origin → app → DB
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Happy-path-only; unbounded input; treating façades as live mainnet/browser/CDN.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** RFC 9110 HTTP; WHATWG Fetch/HTML
- See also track [REFERENCES.md](../REFERENCES.md)
