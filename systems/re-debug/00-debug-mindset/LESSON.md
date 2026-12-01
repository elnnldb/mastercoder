# 00 — Debug mindset

Debug mindset.

## Diagram

```text
  symptom
       │
       ▼
  narrow hypothesis
       │
       ▼
  confirm with evidence
```

## Labs

- `00-01` — Repro minimize
- `00-02` — Hypothesis table

```bash
make lab ID=00-01
```

## Checkpoint

1. Why minimize repro?
2. What is a hypothesis table?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (scientific debugging)
- See also track [REFERENCES.md](../REFERENCES.md)
