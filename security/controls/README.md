# Security Master — code, network, data (defensive, Rust)

**Defensive only.** Secure coding, detection, hardening, privacy, compliance mapping,
and secure release. No exploit development, no unauthorized hacking, no malware.

Language: **Rust** (Cargo workspace). Labs are complete worked examples with
`#[cfg(test)]` contracts — no empty TODOs.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Related: [`../secure-sdlc/`](../secure-sdlc/) (lifecycle gates), [`../appsec-assessment/`](../appsec-assessment/) (authorized assessment methodology)

```bash
cd mastercoder/security/controls
cargo test --workspace --lib   # or: make test
make lab 00-01                 # one lab
./scripts/run-lab.sh 00-01
make lab 00                    # whole module
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Threat modeling](./00-threat-modeling/) | STRIDE + DFD trust edges |
| 01 | [Secure SDL](./01-secure-sdl/) | Gates + severity |
| 02 | [Injection defense](./02-input-validation-injection-defense/) | Parameterized SQL + argv allowlist |
| 03 | [Authn/authz/sessions](./03-authn-authz-sessions/) | PBKDF2 verify + RBAC |
| 04 | [Secrets](./04-secrets-management/) | Redact + safe env load |
| 05 | [Memory-safe patterns](./05-memory-safe-patterns/) | Bounds + zeroize |
| 06 | [Supply chain / SBOM](./06-supply-chain-sbom/) | Parse + license/CVE gate |
| 07 | [TLS hardening](./07-network-tls-hardening-sketch/) | Policy + hostname verify |
| 08 | [Segmentation / ACL](./08-network-segmentation-acl/) | ACL + zone matrix |
| 09 | [Rate-limit defense](./09-ddos-rate-limit-defense/) | Token bucket + per-IP |
| 10 | [Data classification](./10-data-classification/) | Labels + handling |
| 11 | [Encryption rest/transit](./11-encryption-at-rest-transit/) | Envelope + TLS gate |
| 12 | [Privacy / PII](./12-privacy-minimization-pii/) | Mask + retention |
| 13 | [Logging / audit](./13-logging-redaction-audit/) | Redact + audit events |
| 14 | [XP security tests](./14-xp-security-tests/) | Authz property + reject malformed |
| 15 | [Incident response](./15-incident-response-sketch/) | Triage + containment order |
| 16 | [Compliance map](./16-compliance-controls-map/) | Controls + gaps |
| 17 | [Secure release](./17-delivery-secure-release/) | Checklist + checksum |

## Capstones

See [`projects/`](./projects/).

## Rules

- Defense, detection, hardening — never exploit kits.
- Prefer parameterized APIs and allowlists over filters.
- Never log secrets. Fail closed on policy misses.
