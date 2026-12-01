# 19 — OWASP WSTG coverage map

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

Map high-level OWASP WSTG categories to catalog entries and earlier modules. Compute coverage % and list intentional gaps (areas not yet covered by this track's catalogs).

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `lab_19_01_wstg_category_map` — WSTG categories → catalog/module coverage
- `lab_19_02_coverage_percent_gaps` — coverage % helper + gap list

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 19`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Claiming 100% WSTG coverage when gaps remain by design.
- Mapping categories to exploit tutorials instead of detect/remediate catalogs.
- Forgetting client-side and business-logic WSTG areas.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: [OWASP WSTG](https://owasp.org/www-project-web-security-testing-guide/)
- Full map: [REFERENCES.md](../REFERENCES.md) · [VULN_CATALOG.md](../VULN_CATALOG.md)
