# Start here

Goal: **hardcore mastery** of a **Black Duck–like SCA product core** — Software
Composition Analysis, open-source license compliance, vulnerability matching, SBOM,
policy gates, and light ASPM / AI-code OSS risk — learn the hard way in Rust.

Products like **Black Duck SCA** / Polaris-class AppSec platforms combine dependency
inventory, license risk, CVE matching, policy, and reporting. This track builds
**host-testable cores** of that product idea (**vendor-neutral** — teach the domain,
do not reverse-engineer a vendor).

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

**Never:** exploit / PoC kits, pirate license bypass / laundering, malware samples,
or “how to ship known-vuln deps anyway” playbooks.

**Always:** lockfile → inventory IR, purl normalize, transitive depth, SPDX detect,
deny/allow + conflict sketches, synthetic CVE range match, CVSS rollups, KB match
sketches, CycloneDX components emit/parse, security∧legal gates, fix tickets,
CI fail-closed, container layer IR, AI-assisted → SCA required, ASPM posture,
executive release report with blocked components.
Host-testable sketches — **no live NVD scraping, no pirate bypass, no malware**.

Companions: [`../secure-sdlc/`](../secure-sdlc/),
[`../controls/`](../controls/),
[`../ip-ai-protection/`](../ip-ai-protection/),
[`../../engineering/cicd-supply-chain/`](../../engineering/cicd-supply-chain/).

## Session 1

```bash
cd mastercoder/security/sca-oss-risk
make lab 00-01
# or: cargo test -p m00_sca_product_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md` (ethics wall first)
2. Read `00-sca-product-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → lockfile IR → purl → graph depth → SPDX detect
05–09   license policy → CVE match → CVSS → KB match → CycloneDX
10–14   policy AND → tickets → CI gate → container layers → AI SCA flag
15–16   ASPM rollup → delivery SCA report
projects/  proof
```

## Next action

Open `00-sca-product-mindset/src/lab_00_01_pipeline_stages.rs`, run `make lab 00-01`, blank and rebuild.
