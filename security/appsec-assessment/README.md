# AppSec Assessment Master — authorized methodology (Rust)

**Authorized application security assessment / penetration testing methodology for
defenders.** PTES/OWASP Testing Guide–style phases, finding taxonomies, fixture
reviews, risk scoring sketches, reports, retests, and program metrics.

**Not an exploit kit.** No exploit code, attack payloads, cracking recipes, or
unauthorized hacking procedures.

**Ethics (non-negotiable):** You only assess systems you own or have written authorization for.

Language: **Rust** (Cargo workspace). Labs are complete worked examples with
`#[cfg(test)]` contracts — no empty TODOs.

Cross-links:
- Defensive engineering: [`../controls/`](../controls/)
- Secure SDLC companion: [`../secure-sdlc/`](../secure-sdlc/)

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/security/appsec-assessment
cargo test --workspace --lib   # or: make test
make lab 00-01                 # one lab
./scripts/run-lab.sh 00-01
make lab 00                    # whole module
```

## Ethics

| Rule | Meaning |
|------|---------|
| Authorization first | Written RoE / auth required before any “assess” path |
| Own or authorized only | No targets outside engagement scope |
| Taxonomy ≠ exploit | OWASP classes guide remediation, not attack recipes |
| Fixtures only for labs | Parse responses/OpenAPI/HTML **you** author — no live unauthorized scanning |
| Evidence integrity | Chain of custody + digests for assessment artifacts |

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ethics & authorization](./00-ethics-authorization/) | RoE gate + in-scope check |
| 01 | [Scoping & assets](./01-scoping-assets/) | Asset inventory + in-scope filter |
| 02 | [Methodology phases](./02-methodology-phases/) | PTES-like phase machine |
| 03 | [Recon inventory](./03-recon-inventory/) | OpenAPI/HTML fixture enumeration |
| 04 | [OWASP threat mapping](./04-threat-mapping-owasp/) | Class catalog + finding map |
| 05 | [Finding schema](./05-finding-schema/) | Title/severity/evidence/remediation |
| 06 | [HTTP fixture review](./06-http-fixture-review/) | Security headers + cookie flags |
| 07 | [Authz gap analysis](./07-authz-gap-analysis/) | Role matrix vs policy gaps |
| 08 | [Input handling review](./08-input-handling-review/) | Encoder + allowlist presence |
| 09 | [Session/token hygiene](./09-session-token-hygiene/) | Token/session fixture checks |
| 10 | [Business logic abuse cases](./10-business-logic-abuse-cases/) | Abuse-case data + coverage |
| 11 | [Risk scoring CVSS sketch](./11-risk-scoring-cvss-sketch/) | Vector parse + severity band |
| 12 | [Evidence handling](./12-evidence-handling/) | Chain of custody + digest stub |
| 13 | [Report writing](./13-report-writing/) | Report builder + exec summary |
| 14 | [Retest verification](./14-retest-verification/) | Checklist + pass/fail |
| 15 | [Program metrics](./15-program-metrics/) | Burndown + MTTR |
| 16 | [Vuln catalog (core)](./16-vuln-catalog-core/) | Injection/XSS/CSRF/XXE/IDOR/… mechanisms |
| 17 | [Vuln catalog (auth/session)](./17-vuln-catalog-auth-session/) | Authn, MFA classes, session checks, stuffing awareness |
| 18 | [Vuln catalog (API/cloud)](./18-vuln-catalog-api-cloud/) | BOLA/BFLA, JWT/CORS checklists, metadata SSRF |
| 19 | [WSTG coverage map](./19-wstg-coverage-map/) | WSTG → catalog coverage % + gaps |

Human index: [VULN_CATALOG.md](./VULN_CATALOG.md).

## Capstones

See [`projects/`](./projects/).

## Rules

- Defense / methodology / remediation — never exploit kits.
- RoE flag must pass before assessment phase machines advance.
- Prefer fixture analysis and policy-data gap detection over live attack demos.
