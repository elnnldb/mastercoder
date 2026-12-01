# 14 — XP, TDD & Property Mindset

Red → green → refactor. Tests encode the contract; refactor under that safety net.

## Practices

| Practice | Bar |
|----------|-----|
| TDD | One failing assert at a time |
| Refactor | Behavior frozen by tests |
| YAGNI | Second real use before abstraction |
| Properties | Invariants hold for many inputs (proptest later) |


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `14-01` — TDD fizzbuzz
- `14-02` — Refactor messy formatter (keep tests green)
- `14-03` — YAGNI written katas (`labs/14-03-yagni-katas.md`)

```bash
./scripts/run-lab.sh 14-03
```

## Checkpoint

1. What’s your cue to extract a shared module?
2. How do you keep a refactor from “accidentally” changing behavior?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
