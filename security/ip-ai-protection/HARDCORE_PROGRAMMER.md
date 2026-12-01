# Hardcore programmer alignment — IP protection in the Age of AI

Not “ask legal later.” **Own IP as fail-closed gates / provenance / policy systems** —
right kinds vs AI outputs, train allow/deny, SPDX compat, origin sketches, model-card
restrictions, copyright-suspect egress, watermark detect fields, tenant prompt caches,
RAG ACL, trade-secret egress, employee AI policy, ToS ingest flags, SBOM attribution,
DMCA workflow states, weight export ACL, eval leakage, IP release checklist.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Classify © / patent / trade secret / ™ vs AI outputs | Piracy / infringement how-to |
| Fail-closed publish & release gates | Soft-fail “ship anyway” as design |
| Dataset license → train allow/deny | Train-on-anything laundering recipes |
| SPDX express parse + conflict detect | License spoofing / laundering kits |
| Synthetic hash/n-gram overlap sketches | Production plagiarism-evasion tooling |
| Model-card intended use / restrictions | Fake compliance paperwork generators |
| Quote-length + known-phrase egress gates | “Bypass copyright filter” cookbooks |
| Watermark *detect* bit/stat fields as data | DRM circumvention / watermark removal |
| Tenant-keyed prompt cache isolation | Cross-tenant prompt theft attack kits |
| RAG doc ACL before retrieve | ACL-bypass / exfil recipes |
| Secret-pattern + destination allowlist | Trade-secret exfil playbooks |
| Approved-tool catalog + shadow-AI deny | Shadow-AI enablement guides |
| ToS risk *flags* as policy data | Scraping / crawl attack toolkits |
| AI-assisted commit attribution → SBOM | Attribution stripping / fraud |
| DMCA notice→preserve→remove *states* | Takedown-abuse / notice-spam kits |
| Weight export role + clearance gate | Model-steal / weight dump attack kits |
| Test-set contamination membership sketch | Eval cheating / leakage attack recipes |
| IP checklist complete-or-block release | Skip-review “just ship” |

## How the pieces fit

```
00 Mindset ──► 01 Provenance ──► 02 SPDX compat ──► 03 Origin scan ──► 04 Model card
        │
        └──── 05 Output © filter ──► 06 Watermark detect ──► 07 Prompt cache
                              │
         08 RAG ACL ──► 09 TS egress ──► 10 Employee AI policy ──► 11 ToS ingest
                              │
         12 SBOM attribution ──► 13 DMCA workflow ──► 14 Weight ACL
                              │
         15 Eval leakage ──► 16 IP release gate
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Mindset / rights | 00 | ©≠patent≠TS≠™; fail-closed publish |
| Provenance / license | 01–02 | Train gate; SPDX conflict |
| Origin / cards | 03–04 | Overlap sketch; restrictions |
| Egress / marks | 05–06, 09 | Quote/phrase; detect-only; TS allowlist |
| Isolation / ACL | 07–08 | Tenant cache; RAG ACL |
| People / ToS / SBOM | 10–12 | Shadow-AI deny; ToS flags; attribution |
| Process / delivery | 13–16 | DMCA SM; weight ACL; eval; checklist |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
