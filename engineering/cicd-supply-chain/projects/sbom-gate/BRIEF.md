# sbom-gate

## Goal

Generate purl SBOM sketch and deny on banned/empty

## Run

```bash
cd projects/sbom-gate
cargo test
```

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Ethics boundary respected

## Depends

Modules 03.
