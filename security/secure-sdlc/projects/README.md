# Capstones (Rust)

Implement in **Rust**; defensive Secure SDLC only.

| Project | Proves | Depends |
|---------|--------|---------|
| [`threat-model-gate`](./threat-model-gate/BRIEF.md) | STRIDE checklist + trust-boundary DFD gate for a small API | 00, 02, 03 |
| [`sast-sink-scanner`](./sast-sink-scanner/BRIEF.md) | Toy AST/token SAST with HIGH fail-closed findings | 04, 13 |
| [`sbom-cve-gate`](./sbom-cve-gate/BRIEF.md) | SBOM parse + severity gate blocking HIGH/CRITICAL | 05, 13 |
| [`secrets-ci-detector`](./secrets-ci-detector/BRIEF.md) | Regex detectors over teaching fixtures + CI gate | 06, 13 |
| [`release-attestation-kit`](./release-attestation-kit/BRIEF.md) | Checksum + provenance record seal for a release artifact | 14 |
| [`vuln-triage-sla`](./vuln-triage-sla/BRIEF.md) | CVE intake normalize + SLA breach report | 15 |

## Definition of expert

All labs green, teach checkpoints, ≥3 capstones — including one CI gate and one release/attestation.
