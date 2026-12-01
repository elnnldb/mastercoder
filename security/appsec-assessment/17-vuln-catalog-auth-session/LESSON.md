# 17 — Vulnerability catalog (auth & session)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

Focus: authentication failures, session hygiene *checks*, credential-stuffing *awareness* (rate limits / detection presence — not how to stuff), MFA bypass *classes* as checklist items, and password-storage failures (link conceptually to crypto tracks).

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

- `lab_17_01_authn_mfa_password` — Authn failures, MFA bypass classes, password storage
- `lab_17_02_session_fixation_stuffing` — Session fixation/hijack checks + stuffing awareness

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 17`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Turning session checks into hijack tutorials.
- Documenting how to stuff credentials instead of detecting rate-limit gaps.
- Ignoring password-storage linkage to vetted KDFs (crypto track).

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP A07 / ASVS V2–V3 / NIST SP 800-63B
- Full map: [REFERENCES.md](../REFERENCES.md) · [VULN_CATALOG.md](../VULN_CATALOG.md)
