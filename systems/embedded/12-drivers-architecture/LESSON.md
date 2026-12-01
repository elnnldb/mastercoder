# 12 — Drivers architecture

Layer hardware: App → Driver → HAL → MMIO. Invert dependencies so drivers are testable on host.

## Labs

- `12-01` — Layered HAL
- `12-02` — Dependency inversion for drivers

```bash
make lab ID=12-01
```

## Standards

- **PRIMARY:** Industry practice (driver layering)
- See also track [REFERENCES.md](../REFERENCES.md)
