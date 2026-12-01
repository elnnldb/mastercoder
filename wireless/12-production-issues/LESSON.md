# 12 — Production issues

Retries and bounded queue drops under radio load.

## Labs

- `12-01` — Scan retry
- `12-02` — Queue drop

```bash
make lab ID=12-01
```

## Checkpoint

1. When to stop retrying?
2. Drop-oldest vs reject-new?

## Standards

- **PRIMARY:** Industry practice (field RF / stack failures)
- See also track [REFERENCES.md](../REFERENCES.md)
