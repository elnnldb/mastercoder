# CI/CD & Supply Chain — hardcore **delivery integrity** (Rust)

Become expert at **CI/CD and software supply-chain controls** in Rust: pipeline-as-code
mindset, fail-closed gates, typed pipeline stage IR, artifact digests + attestation
envelopes, SBOM purl generate/consume gates, SLSA provenance builder/materials,
Sigstore verify *structure* (signature present + identity allowlist), admission
policy (deploy blocked without attest), secret-scan CI deny, SemVer major break
blocks, ephemeral runner wipe isolation, matrix OS×arch jobs, cache-key scope
anti-poison, OIDC federated cloud aud/sub claims, canary metrics gates, revision
pin rollback, and provenance-chain admission — all **host-testable**
(`cargo test --workspace --lib`).

## Safety

**DEFENSE ONLY.** Teach supply-chain *verification and policy gates*. This track
never includes bypassing production signing, forging attestations for abuse, or
evading real admission controllers.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/cicd-supply-chain
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [CI/CD mindset](./00-cicd-mindset/) | Pipeline as code; fail-closed gates |
| 01 | [Pipeline stages IR](./01-pipeline-stages-ir/) | checkout→…→deploy order |
| 02 | [Artifact hash/attest](./02-artifact-hash-attest/) | sha256 + envelope fields |
| 03 | [SBOM sketch](./03-sbom-generate-consume-sketch/) | purl list → gate |
| 04 | [SLSA provenance](./04-provenance-slsa-sketch/) | builder id / materials |
| 05 | [Sigstore verify](./05-sigstore-verify-sketch/) | sig present + identity allowlist |
| 06 | [Admission gate](./06-admission-policy-gate/) | deploy blocked without attest |
| 07 | [Secret scan CI](./07-secret-scan-ci-gate/) | pattern deny |
| 08 | [Dependency diff](./08-dependency-diff-break/) | semver major blocks |
| 09 | [Runner isolation](./09-ephemeral-runner-isolation/) | workspace wipe gate |
| 10 | [Matrix build](./10-matrix-build-sketch/) | os×arch jobs |
| 11 | [Cache poison awareness](./11-cache-poison-awareness/) | cache key scope |
| 12 | [OIDC federation](./12-oidc-federated-cloud-sketch/) | aud/sub claims |
| 13 | [Canary gate](./13-canary-deploy-gate/) | metrics threshold |
| 14 | [Rollback pin](./14-rollback-revision-pin/) | revision pin |
| 15 | [Provenance consumer](./15-delivery-provenance-consumer/) | admission verifies chain |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — fixtures/mocks.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defense: verify/gate only — no signing bypass or admission evasion.
- Industry tools (GitHub Actions, Sigstore, SLSA) are vocabulary — not product lock-in.
