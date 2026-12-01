# SE / Architecture — standards & industry references

Architecture and engineering process citations. ISO/IEEE where they exist; named industry models (C4, ADR, SRE, XP) where practice is de facto standard.

Primary portals: [ISO](https://www.iso.org/), [IEEE Standards](https://standards.ieee.org/), [OpenTelemetry](https://opentelemetry.io/docs/specs/), [C4 Model](https://c4model.com/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-eng-mindset-quality | [ISO/IEC/IEEE 12207:2017](https://www.iso.org/standard/63712.html); [ISO/IEC 25010:2011](https://www.iso.org/standard/35733.html) | Software life cycle processes; product quality model |
| 01-requirements-adrs | [ISO/IEC/IEEE 42010:2022](https://www.iso.org/standard/74393.html); Architecture Decision Records (Nygard, industry) | Architecture description; ADR lifecycle practice |
| 02-modular-boundaries | [ISO/IEC/IEEE 42010:2022](https://www.iso.org/standard/74393.html); [C4 model](https://c4model.com/) (Simon Brown, industry) | Context/container/component views for boundaries |
| 03-solid-deep | SOLID principles (Martin, industry); [ISO/IEC 25010:2011](https://www.iso.org/standard/35733.html) | Maintainability / modularity quality characteristics |
| 04-hexagonal-clean | Hexagonal architecture (Cockburn, industry); Clean Architecture (Martin, industry) | Ports & adapters; dependency rule |
| 05-ddd-tactical-sketch | Domain-Driven Design (Evans, industry) | Aggregates, value objects, bounded contexts |
| 06-event-driven-arch | [CloudEvents](https://github.com/cloudevents/spec) (CNCF); Kafka protocol / AMQP 1.0 (OASIS, industry) | Event envelope conventions; broker semantics |
| 07-api-design-versioning | [RFC 9110](https://datatracker.ietf.org/doc/html/rfc9110); [SemVer 2.0.0](https://semver.org/); [OpenAPI Specification](https://spec.openapis.org/oas/latest.html) | HTTP semantics; compatibility; API description |
| 08-testing-pyramid-contracts | ISTQB syllabi (light); consumer-driven contracts (industry, e.g. Pact) | Test levels; contract testing practice |
| 09-ci-cd-quality-gates | [ISO/IEC/IEEE 12207:2017](https://www.iso.org/standard/63712.html); CI/CD pipeline practice (industry) | Verification/validation activities in the lifecycle |
| 10-observability-sre-sketch | [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/); Site Reliability Engineering (Google, industry) | Signals, SLI/SLO, error budgets |
| 11-evolution-strangler | Strangler Fig Application (Fowler, industry); [ISO/IEC/IEEE 42010:2022](https://www.iso.org/standard/74393.html) | Evolutionary architecture / migration views |
| 12-tradeoff-records | [ISO/IEC/IEEE 42010:2022](https://www.iso.org/standard/74393.html); ADR practice (industry) | Decision rationale and tradeoff documentation |
| 13-production-incidents-postmortem | [ITIL](https://www.axelos.com/certifications/itil-service-management) Incident Management (light); SRE postmortems (Google, industry) | Incident process; blameless learning |
| 14-team-practices-xp | Extreme Programming Explained (Beck, industry) | Pairing, feedback loops, sustainable pace |
| 15-delivery-platform-think | [ITIL](https://www.axelos.com/certifications/itil-service-management) (light); Team Topologies (Skelton/Pais, industry) | Service catalog / platform-as-product thinking |
| 16-otlp-exporter-facade | [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/) / OTLP exporter concepts | Batch export + retry; fail-closed endpoint (sketch) |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| Architecture description | [ISO/IEC/IEEE 42010:2022](https://www.iso.org/standard/74393.html) | Primary architecture framing standard |
| Life cycle | [ISO/IEC/IEEE 12207:2017](https://www.iso.org/standard/63712.html) | Process reference for engineering activities |
| Diagramming | [C4 model](https://c4model.com/) | Industry de facto multi-level diagrams |
| Service management | [ITIL](https://www.axelos.com/certifications/itil-service-management) | Light touch for incidents/service ops |
| Observability | [OpenTelemetry Spec](https://opentelemetry.io/docs/specs/otel/); [OpenMetrics](https://openmetrics.io/) | Telemetry and metrics exposition |
