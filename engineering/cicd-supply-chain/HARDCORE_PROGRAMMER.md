# Hardcore programmer alignment — CI/CD & supply chain

Not “green badge on main.” **Own delivery integrity** — pipeline-as-code,
fail-closed gates, digests, attestations, SBOM gates, SLSA provenance, Sigstore
identity structure, admission, secret scan, SemVer breaks, ephemeral runners,
matrix, cache scope, OIDC claims, canary, rollback, provenance consumers.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| PipelineSpec as code | Full GitHub Actions / GitLab CI engines |
| Fail-closed gate Decision | Vendor policy consoles |
| Stage IR order validate | Polyglot workflow DSLs |
| SHA-256 hex shape + toy digest | Production signing HSMs |
| Attestation envelope fields | Full in-toto layouts |
| purl SBOM + banned gate | Full SPDX/CycloneDX toolchains |
| Builder id + materials | Full SLSA builders |
| Sig present + identity allowlist | Real Fulcio/Rekor crypto verify |
| Admission require attest | Live Kubernetes admission webhooks |
| Secret pattern deny | Full secret scanning SaaS |
| SemVer major block | Automated Dependabot policy platforms |
| Workspace wipe gate | Managed ephemeral VM fleets |
| Matrix OS×arch expand | Cross-compile toolchains |
| Cache key scope isolation | Shared remote cache backends |
| OIDC aud/sub validate | Live cloud STS federation |
| Canary metrics threshold | Full progressive delivery meshes |
| Revision pin rollback | Multi-cluster CD orchestrators |
| Provenance chain admit | Full binary authorization products |

## How the pieces fit

```
00 Mindset ──► 01 Stages IR ──► 02 Digest/Attest ──► 03 SBOM ──► 04 SLSA
        │
        └──── 05 Sigstore ──► 06 Admission ──► 07 Secrets ──► 08 SemVer ──► 09 Runners
                              │
         10 Matrix ──► 11 Cache ──► 12 OIDC ──► 13 Canary ──► 14 Rollback ──► 15 Chain
```

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
