# 10 — GPU memory coalesce sketch

## Mental model

```
Consecutive addresses → fewer memory transactions. Bank conflicts serialize shared loads.
```

## Labs

- `10-01 Coalesce access`
- `10-02 Bank conflict`

```bash
make lab ID=10-01
```

## Checkpoint

1. Why does stride-1 touch fewer segments than stride-32?
2. What is conflict degree for indices `{0,32,64}` with 32 banks?

## Standards

- **PRIMARY:** Vendor GPU programming guides
- See also track [REFERENCES.md](../REFERENCES.md)
