# Standards & references — IP protection in the Age of AI

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-ip-ai-mindset` | Berne Convention (high-level copyright); patent / trade secret / trademark basics | Right kinds vs AI outputs; fail-closed publish |
| `01-ownership-training-data-provenance` | Creative Commons; dataset license practice | Provenance record → train gate |
| `02-license-compat-matrix` | **SPDX** License List / expressions | Parse + conflict detect sketch |
| `03-code-snippet-origin-scan` | Industry origin / similarity practice (defensive) | Synthetic hash/n-gram only |
| `04-model-card-ip-fields` | **Model cards** (Mitchell et al.); EU AI Act high-level transparency | Intended use / train summary / restrictions |
| `05-output-filter-copyright-suspect` | US copyright AI guidance (industry high-level); fair-use *awareness* | Quote-length + known-phrase gates |
| `06-watermark-detect-sketch` | Industry watermark *detection* concepts | Fields as data — detect, not strip |
| `07-prompt-caching-confidentiality` | OWASP LLM (sensitive info / data leakage — defensive) | Tenant isolation |
| `08-rag-corpus-acl` | Least-privilege / ACL practice; OWASP LLM data leakage | ACL before retrieve |
| `09-trade-secret-egress-gate` | Trade-secret protection practice; DLP egress concepts | Pattern + destination allowlist |
| `10-employee-ai-use-policy` | Acceptable-use / shadow-IT policy practice | Approved catalog + deny |
| `11-third-party-tos-ingest-gate` | Website ToS / robots policy *flags* as data | Policy risk — not scrape kits |
| `12-generated-code-sbom-link` | SBOM / provenance attribution practice | AI-assisted commit gate |
| `13-dmca-takedown-workflow-sketch` | DMCA notice-and-takedown *workflow* (high-level) | States only — not legal advice |
| `14-model-weight-access-control` | Access control / crown-jewel IP practice | Export role + clearance |
| `15-eval-leakage-prevention` | Eval hygiene / contamination practice; NIST AI RMF (high-level) | Membership sketch |
| `16-delivery-ip-review-gate` | Release governance / checklist practice | Complete-or-block |

Primary anchors:

- **[SPDX License List](https://spdx.org/licenses/)** — license identifiers & expression vocabulary
- **[Berne Convention](https://www.wipo.int/treaties/en/ip/berne/)** — high-level copyright basics (not a lab statute dump)
- **[Creative Commons](https://creativecommons.org/)** — dataset / content license vocabulary
- **[Model Cards (Mitchell et al.)](https://arxiv.org/abs/1810.03993)** — intended use / training / restrictions fields
- **[EU AI Act](https://artificialintelligenceact.eu/)** — high-level transparency / documentation vocabulary
- **US Copyright Office AI guidance** — industry high-level authorship / registration awareness (not legal advice)
- **[OWASP Top 10 for LLM Applications](https://owasp.org/www-project-top-10-for-large-language-model-applications/)** — IP / data-leakage **defensive** map
- **[NIST AI Risk Management Framework](https://www.nist.gov/itl/ai-risk-management-framework)** — high-level governance vocabulary

Labs are host-testable compliance sketches — **not legal advice**, piracy tools, DRM circumvention, or model-steal kits.
