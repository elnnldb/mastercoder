# safety-filter-chain

## Goal

Input PII/injection → model mock → output toxicity/PII

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Input redact + injection heuristic deny
- [ ] Mock completion
- [ ] Output toxicity + PII egress gates
- [ ] DEFENSE ONLY — no jailbreak/bypass content
- [ ] Host-testable sketches — fixtures/mocks only; no GPU training

## Depends

Modules 12, 13.
