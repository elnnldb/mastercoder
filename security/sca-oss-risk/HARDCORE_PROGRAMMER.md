# Hardcore programmer alignment — SCA / OSS risk

Not “scan later.” **Own SCA as inventory → match → policy → fail-closed gate** —
lockfile IR, purl identity, transitive depth, SPDX + deny/allow, synthetic CVE
ranges, CVSS rollups, KB match sketches, CycloneDX SBOM, security∧legal profiles,
fix tickets, CI gates, container layers, AI-code SCA required, ASPM posture,
executive blocked-component reports.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| Lockfile / manifest → DepIR | Exploit / RCE PoC kits |
| PURL build + normalize | Identity spoof to hide vulns |
| Transitive depth classify | Deliberate dependency confusion attacks |
| Declared license → SPDX / NOASSERTION | Pirate license bypass / laundering |
| Deny-list + GPL/Apache conflict sketch | “Ship GPL as MIT” recipes |
| Synthetic CVE + version-range match | Live weaponized exploit payloads |
| CVSS band → component max severity | Severity inflation / fraud tooling |
| Hash/n-gram KB match *sketch* | Production malware packing |
| CycloneDX components emit/parse | SBOM forgery to pass audits |
| Security ∧ legal policy gates | Soft-fail “ship CRITICAL” as design |
| Finding → ticket + upgrade advice | Ignore-vuln dark patterns |
| CI fail on CRITICAL / denied license | Gate-bypass CI hacks |
| Container layer → package IR | Image backdoor insertion kits |
| AI-assisted → SCA scan required | Skip-scan for AI code |
| ASPM severity posture rollup | Risk-washing dashboards |
| Executive counts + blocked list | Hide blocked components |

## How the pieces fit

```
00 Mindset ──► 01 Manifest IR ──► 02 PURL ──► 03 Graph depth ──► 04 SPDX
        │
        └──── 05 License policy ──► 06 CVE match ──► 07 CVSS ──► 08 KB match
                              │
         09 CycloneDX ──► 10 Policy AND ──► 11 Tickets ──► 12 CI gate
                              │
         13 Container layers ──► 14 AI SCA flag ──► 15 ASPM ──► 16 Report
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Pipeline / IR | 00–01 | Stages; lockfile → DepIR |
| Identity / graph | 02–03 | PURL; Direct vs Transitive |
| License | 04–05 | SPDX; deny + conflict |
| Vuln / severity | 06–07 | Range match; max CVSS |
| Match / SBOM | 08–09 | KB hit; components[] |
| Policy / CI | 10–12 | AND gates; fail-closed CI |
| Surface / AI / ASPM | 13–15 | Layers; SCA required; posture |
| Delivery | 16 | Counts + blocked list |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
