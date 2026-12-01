# 00 — RF mindset

Spectrum, range, and duty cycle are data — not vibes.

## Diagram

```text
  RF PHY
       │
       ▼
  link / MAC
       │
       ▼
  secure element / app
```

## Labs

- `00-01` — Spectrum bins
- `00-02` — Range / duty

```bash
make lab ID=00-01
```

## Checkpoint

1. What does duty cycle buy you in coexistence?
2. Why is FSPL a sketch not a guarantee?

## Standards

- **PRIMARY:** ITU/national RF regulations; industry link-budget practice
- See also track [REFERENCES.md](../REFERENCES.md)
