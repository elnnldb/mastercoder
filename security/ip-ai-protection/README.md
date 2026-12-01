# IP protection in the Age of AI — hardcore **defensive / compliance gates** (Rust)

Become expert at **Intellectual Property protection around AI systems** in Rust:
right kinds (copyright / patent / trade secret / trademark) vs AI outputs, fail-closed
publish gates, training-data provenance → train allow/deny, SPDX express parse +
compat conflict detect, synthetic code-origin hash/n-gram sketches, model-card IP
fields + restrictions, copyright-suspect output filters, watermark *detect* fields
(as data), tenant-isolated prompt caches, RAG corpus ACL before retrieve, trade-secret
egress (pattern + destination allowlist), employee approved-tool / shadow-AI deny,
third-party ToS ingest *risk flags* (policy data — not scrape kits), AI-assisted
commit attribution → SBOM link, DMCA notice→preserve→remove workflow sketch,
model-weight export ACL + clearance, eval leakage / contamination gates, and delivery
IP checklist release gates — all **host-testable** (`cargo test --workspace --lib`).

> Real counsel / filings / production DLP are industry follow-ons — **labs never
> require piracy tools, DRM breakers, or model-steal kits**.

## Ethics

**DEFENSIVE / COMPLIANCE / FAIL-CLOSED ONLY.** Teach provenance gates, license
compat, egress filters, ACL, attribution, and release checklists. This track never
includes piracy, DRM circumvention, scraping attack kits, or weight-theft recipes.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/security/ip-ai-protection
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [IP/AI mindset](./00-ip-ai-mindset/) | ©/patent/TS/™ vs AI; fail-closed publish |
| 01 | [Training provenance](./01-ownership-training-data-provenance/) | Dataset license → train gate |
| 02 | [License compat](./02-license-compat-matrix/) | SPDX express → conflict detect |
| 03 | [Origin scan](./03-code-snippet-origin-scan/) | Hash/n-gram overlap sketch |
| 04 | [Model-card IP](./04-model-card-ip-fields/) | Intended use / training / restrictions |
| 05 | [Output © filter](./05-output-filter-copyright-suspect/) | Quote-length + known-phrase |
| 06 | [Watermark detect](./06-watermark-detect-sketch/) | Bit/stat mark fields as data |
| 07 | [Prompt cache](./07-prompt-caching-confidentiality/) | Tenant isolation |
| 08 | [RAG ACL](./08-rag-corpus-acl/) | Doc ACL before retrieve |
| 09 | [TS egress](./09-trade-secret-egress-gate/) | Secret pattern + dest allowlist |
| 10 | [Employee AI policy](./10-employee-ai-use-policy/) | Approved tools / shadow-AI deny |
| 11 | [ToS ingest](./11-third-party-tos-ingest-gate/) | ToS risk flags → ingest gate |
| 12 | [SBOM attribution](./12-generated-code-sbom-link/) | AI commit → attribution required |
| 13 | [DMCA workflow](./13-dmca-takedown-workflow-sketch/) | Notice → preserve → remove |
| 14 | [Weight ACL](./14-model-weight-access-control/) | Who can export weights |
| 15 | [Eval leakage](./15-eval-leakage-prevention/) | Test-set contamination sketch |
| 16 | [IP release](./16-delivery-ip-review-gate/) | Checklist or block release |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — fixtures/mocks.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Ethics: defensive / compliance / fail-closed only — no piracy, DRM circumvention, or model-steal content.
- Industry standards (SPDX, CC, model cards, OWASP LLM, NIST AI RMF, EU AI Act high-level) are vocabulary — not legal advice.
