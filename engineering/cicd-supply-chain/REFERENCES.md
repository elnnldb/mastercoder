# Standards & references — CI/CD & supply chain

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-cicd-mindset` | **NIST SSDF** | Pipeline as code; fail closed |
| `01-pipeline-stages-ir` | CI/CD staged delivery practice | IR order |
| `02-artifact-hash-attest` | **in-toto** attestation envelope concepts | Digest + fields |
| `03-sbom-generate-consume-sketch` | **SPDX / CycloneDX**; package-url | purl → gate |
| `04-provenance-slsa-sketch` | **SLSA** provenance | Builder / materials |
| `05-sigstore-verify-sketch` | **Sigstore** concepts | Structure only |
| `06-admission-policy-gate` | Admission / binary auth practice | Require attest |
| `07-secret-scan-ci-gate` | NIST SSDF secret protection | Pattern deny |
| `08-dependency-diff-break` | **SemVer 2.0.0** | Major blocks |
| `09-ephemeral-runner-isolation` | Ephemeral runner practice | Wipe gate |
| `10-matrix-build-sketch` | CI matrix practice | OS×arch |
| `11-cache-poison-awareness` | CI cache poisoning awareness | Key scope |
| `12-oidc-federated-cloud-sketch` | OIDC federation to cloud | aud/sub |
| `13-canary-deploy-gate` | Progressive delivery practice | Metrics gate |
| `14-rollback-revision-pin` | Immutable revision practice | Pin + rollback |
| `15-delivery-provenance-consumer` | SLSA / in-toto verify at admit | Chain |

Primary anchors:

- **[SLSA](https://slsa.dev/)** — supply-chain levels & provenance
- **[in-toto](https://in-toto.io/)** — attestation / layout concepts
- **[SPDX](https://spdx.dev/)** / **[CycloneDX](https://cyclonedx.org/)** — SBOM
- **[Sigstore](https://www.sigstore.dev/)** — signing & identity concepts
- **[NIST SSDF](https://csrc.nist.gov/projects/ssdf)** — secure software development framework
- **[SemVer](https://semver.org/)** — major = breaking
