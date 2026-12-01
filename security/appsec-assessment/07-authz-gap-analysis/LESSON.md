# 07 — Authz gap analysis (policy data)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `lab_07_01_role_matrix` — Role × endpoint policy matrix
- `lab_07_02_missing_check_detect` — Detect missing authz checks in policy data

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 07`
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

- Primary: OWASP ASVS V4 / OWASP WSTG Authorization
- Full map: [REFERENCES.md](../REFERENCES.md)
