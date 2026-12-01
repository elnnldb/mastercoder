# Secure SDLC Master — AppSec lifecycle (defensive, Rust)

**Defensive only.** Secure Software Development Lifecycle: requirements → design →
implementation gates → verification → attested release → vuln response. No exploit
development, no unauthorized hacking, no malware.

Language: **Rust** (Cargo workspace). Labs are complete worked examples with
`#[cfg(test)]` contracts — no empty TODOs.

Overlap: this track is **lifecycle/process + gates**; [`../controls/`](../controls/) is
broader defensive **controls**; [`../appsec-assessment/`](../appsec-assessment/) is
**authorized assessment methodology** (RoE → report → retest).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/secure-sdlc
cargo test --workspace --lib   # or: make test
make lab 00-01                 # one lab
./scripts/run-lab.sh 00-01
make lab 00                    # whole module
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [AppSec mindset](./00-appsec-mindset/) | CIA + abuse cases |
| 01 | [Security requirements](./01-security-requirements/) | Stories + abuse-as-data |
| 02 | [Threat modeling STRIDE](./02-threat-modeling-stride/) | Checklist engine + maps |
| 03 | [Secure design reviews](./03-secure-design-reviews/) | Trust boundaries + DFD |
| 04 | [SAST patterns](./04-sast-patterns/) | Sink + taint token findings |
| 05 | [Dependency SBOM/CVE](./05-dependency-sbom-cve/) | Parse + severity gate |
| 06 | [Secrets scanning](./06-secrets-scanning/) | Regex detectors on fixtures |
| 07 | [Secure coding gates](./07-secure-coding-gates/) | Validation + deny-default |
| 08 | [Authn/authz design](./08-authn-authz-design/) | RBAC matrix + escalation |
| 09 | [Crypto correct-use gates](./09-crypto-correct-use-gates/) | Forbid ECB/MD5; allowlist |
| 10 | [DAST smoke checklist](./10-dast-smoke-checklist/) | Security header fixtures |
| 11 | [Code review security](./11-code-review-security/) | Checklist + scoring |
| 12 | [Security test cases](./12-security-test-cases/) | Negative + authz deny |
| 13 | [CI security pipeline](./13-ci-security-pipeline/) | Aggregate; fail on HIGH |
| 14 | [Release attestation](./14-release-attestation/) | Checksum + provenance |
| 15 | [Incident / vuln mgmt](./15-incident-vuln-mgmt/) | CVE intake + triage SLA |
| 16 | [Training metrics](./16-training-metrics/) | Control coverage + gaps |

## Capstones

See [`projects/`](./projects/).

## Rules

- Defense, gates, process — never exploit kits.
- Fail closed on HIGH/CRITICAL where policy says so.
- Teaching fixtures only for secret patterns. Never log real secrets.
