# 18 — Vulnerability catalog (API & cloud)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

**Ethics:** You only assess systems you own or have written authorization for.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
This track is **authorized assessment methodology for defenders** — never an exploit kit.

Focus: broken object/function-level authorization, excessive data exposure, rate-limit gaps, JWT misconfig *checklists* (including `alg:none` as a *detect* item — not a forge tutorial), SSRF toward cloud metadata, and CORS misconfig checklists.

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

- `lab_18_01_bola_bfla_exposure_rate` — BOLA/BFLA, excessive exposure, rate limiting
- `lab_18_02_jwt_ssrf_cors` — JWT checklist, metadata SSRF, CORS checklist

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 18`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Turning JWT `alg:none` into a token-forgery walkthrough.
- Treating metadata SSRF as a cloud-attack lab instead of egress allowlist review.
- Skipping function-level authz when only checking object IDs.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: OWASP API Security Top 10 / WSTG / CWE
- Full map: [REFERENCES.md](../REFERENCES.md) · [VULN_CATALOG.md](../VULN_CATALOG.md)
