# 15 — Incident / vuln mgmt

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — Secure SDLC gates, reviews, and response — never exploit kits.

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

- `lab_15_01_cve_intake` — CVE intake normalize
- `lab_15_02_triage_sla` — Triage SLA clock

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 15` or `cargo test -p` for this crate.
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Treating SDLC checklists as paperwork instead of enforceable gates.
- Scanning without fail-closed policy (HIGH still merges).
- Confusing this lifecycle track with raw control drills in `../controls/`.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: NIST SP 800-61 / ISO/IEC 29147 / ISO/IEC 30111
- Full map: [REFERENCES.md](../REFERENCES.md)
