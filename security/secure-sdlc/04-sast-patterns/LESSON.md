# 04 — SAST patterns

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

- `lab_04_01_dangerous_sink_detect` — Dangerous sink detection
- `lab_04_02_taint_token_scan` — Taint-ish token stream scan

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 04` or `cargo test -p` for this crate.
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

- Primary: OWASP ASVS / CWE / NIST SSDF PW.7
- Full map: [REFERENCES.md](../REFERENCES.md)
