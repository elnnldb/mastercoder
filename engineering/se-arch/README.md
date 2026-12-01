# SE / Architecture Master — software engineering & architecture (Rust)

Requirements → modular boundaries → SOLID/hexagonal/DDD sketches → events & APIs →
testing/CI → SRE → evolutionary architecture → incidents → team XP → platforms.

Language: **Rust** (Cargo workspace). Labs are complete worked examples with
`#[cfg(test)]` contracts — no empty TODOs.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/se-arch
cargo test --workspace --lib   # or: make test
make lab 00-01                 # one lab
./scripts/run-lab.sh 00-01
make lab 00                    # whole module
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Eng mindset & quality](./00-eng-mindset-quality/) | DoD + quality gates |
| 01 | [Requirements & ADRs](./01-requirements-adrs/) | SHALL/MUST parse; ADR lifecycle |
| 02 | [Modular boundaries](./02-modular-boundaries/) | Dep graph + cycle detect |
| 03 | [SOLID deep](./03-solid-deep/) | SRP service + DIP notifier |
| 04 | [Hexagonal / clean](./04-hexagonal-clean/) | Ports/adapters + use case |
| 05 | [DDD tactical](./05-ddd-tactical-sketch/) | Money VO + order aggregate |
| 06 | [Event-driven](./06-event-driven-arch/) | Bus + outbox |
| 07 | [API versioning](./07-api-design-versioning/) | Semver compat + Accept |
| 08 | [Testing pyramid](./08-testing-pyramid-contracts/) | Contracts + ratios |
| 09 | [CI/CD gates](./09-ci-cd-quality-gates/) | Pipeline + coverage floor |
| 10 | [Observability / SRE](./10-observability-sre-sketch/) | SLI/SLO + error budget |
| 11 | [Strangler evolution](./11-evolution-strangler/) | Route + shadow compare |
| 12 | [Tradeoff records](./12-tradeoff-records/) | Matrix + decision record |
| 13 | [Incidents / postmortem](./13-production-incidents-postmortem/) | Timeline + blameless actions |
| 14 | [Team XP](./14-team-practices-xp/) | Pairing + estimates |
| 15 | [Platform think](./15-delivery-platform-think/) | Capabilities + catalog |
| 16 | [OTLP exporter façade](./16-otlp-exporter-facade/) | Batch export + fail-closed endpoint |

## Capstones

See [`projects/`](./projects/).

## Rules

- Prefer reversible decisions documented as ADRs.
- Keep domain pure; push I/O to adapters.
- Measure SLOs; spend error budget deliberately.
- Postmortems produce owned systemic actions — not blame.
