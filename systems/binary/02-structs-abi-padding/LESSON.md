# 02 — Structs / ABI padding

Padding vs manual wire layout.

## Labs

- `02-01` — Padding offsets
- `02-02` — Wire layout

```bash
make lab ID=02-01
```

## Checkpoint

1. Why is sizeof(padded) ≥ 12?
2. Why not cast structs onto packets?

## Standards

- **PRIMARY:** System V ABI / AAPCS (struct layout)
- See also track [REFERENCES.md](../REFERENCES.md)
