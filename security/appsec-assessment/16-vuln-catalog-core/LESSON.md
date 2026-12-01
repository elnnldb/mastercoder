# 16 — Vulnerability catalog (core mechanisms)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

Catalog entries describe **how a class of weakness arises**, **what to look for in your own fixtures/code**, and **how to remediate**. They are not attack recipes.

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

- `lab_16_01_vuln_mechanism_schema` — `VulnMechanism` record + required-field checks
- `lab_16_02_injection_xss_family` — Injection family + XSS type entries
- `lab_16_03_access_parse_misconfig` — CSRF/XXE/path/redirect/IDOR/mass-assign/deser/SSRF/headers

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 16`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Treating CWE/OWASP labels as exploit cookbooks.
- Skipping detect checklists that only look at *your* app fixtures.
- Omitting remediation when adding a catalog row.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP Top 10 / CWE / OWASP WSTG (input & config)
- Full map: [REFERENCES.md](../REFERENCES.md) · human table: [VULN_CATALOG.md](../VULN_CATALOG.md)
