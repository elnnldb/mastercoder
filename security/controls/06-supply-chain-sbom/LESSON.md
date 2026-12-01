# 06 — Supply chain / SBOM

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All examples are **defensive** — secure coding, detection, hardening.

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

- `lab_06_01_sbom_parse` — SBOM component parse
- `lab_06_02_license_cve_gate` — License + CVE gate

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 06` or `cargo test 06-supply-chain-sbom/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Treating allowlists as optional.
- Logging secrets “just for debug.”

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: NTIA SBOM / SPDX / CycloneDX
- Full map: [REFERENCES.md](../REFERENCES.md)
