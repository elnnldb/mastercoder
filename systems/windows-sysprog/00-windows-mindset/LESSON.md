**No malware, no privilege-escalation kits, no real kernel drivers.**

# 00 — Windows sysprog mindset

## Mental model

Host façades of Win32 concepts.

## Diagram

```text
HANDLE/path/ACL
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Happy-path-only; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Win32 conceptual docs
- See also track [REFERENCES.md](../REFERENCES.md)
