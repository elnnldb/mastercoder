# 09 — Session / token hygiene (fixtures)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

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

- `lab_09_01_token_property_inspect` — Inspect token properties in fixtures
- `lab_09_02_session_cookie_hygiene` — Session cookie hygiene checklist

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 09`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skipping the Rules of Engagement gate.
- Treating taxonomy labels as attack recipes.
- Confusing fixture analysis with live unauthorized scanning.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP ASVS V3 / NIST SP 800-63B
- Full map: [REFERENCES.md](../REFERENCES.md)
