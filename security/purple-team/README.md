# Purple Team — hardcore **authorized adversarial simulation for defense**

Become expert at **purple-team loops** in Rust: ethics & RoE, engagement
types (red/blue/purple), kill-chain state machines, MITRE ATT&CK tactic→technique
catalogs, authorized red methodology phases (no exploits), blue detection
engineering on synthetic telemetry, scenario packs (phishing→cred, ransomware-like,
insider exfil, cloud token theft, supply-chain) as narrative + detections + controls,
attack-path graphs, inject→detect purple loops, containment playbooks, tabletop
exercise runners, MTTDetect/MTTContain metrics, and after-action reports — all
host-runnable (`cargo test --workspace --lib`).

## Ethics

**AUTHORIZED PURPLE TEAM / DEFENSE ONLY.** This track never includes exploit/PoC
code, payloads, shellcode, ransomware/malware source, phishing kits, credential
cracking how-tos, WAF/EDR bypass cookbooks, or step-by-step compromise recipes.

Offense content is **adversary emulation for defense**: taxonomy, fixtures,
detection opportunities, controls, and IR playbooks in authorized environments.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)
- Scenarios: [SCENARIOS.md](./SCENARIOS.md)

Companion: [`../appsec-assessment/`](../appsec-assessment/), [`../controls/`](../controls/),
[`../secure-sdlc/`](../secure-sdlc/), [`../malware-analysis/`](../malware-analysis/).

```bash
cd mastercoder/security/purple-team
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Ethics / RoE](./00-ethics-authorization-purple/) | Fail-closed auth + engagement type |
| 01 | [Kill-chain](./01-kill-chain-mental-model/) | Phase order + state machine |
| 02 | [ATT&CK catalog](./02-attck-matrix-catalog/) | Tactic → techniques as data |
| 03 | [Red phases](./03-red-methodology-phases/) | Authorized recon→report (no exploits) |
| 04 | [Blue detection](./04-blue-detection-engineering/) | Rule on synthetic logs |
| 05 | [Phish→cred scenario](./05-scenario-phishing-credential/) | Narrative + detections + controls |
| 06 | [Ransomware-like](./06-scenario-ransomware-like/) | Stages + backup/IR gates |
| 07 | [Insider exfil](./07-scenario-insider-data-exfil/) | DLP detections on fixtures |
| 08 | [Cloud token](./08-scenario-cloud-token-theft/) | IMDSv2 / token hygiene |
| 09 | [Supply-chain](./09-scenario-supply-chain/) | Dep / CI integrity detections |
| 10 | [Attack-path graph](./10-attack-path-graph/) | Assets + technique edges |
| 11 | [Purple loop](./11-purple-loop-inject-detect/) | Inject fixture → detector fires |
| 12 | [Containment](./12-containment-playbook/) | Isolate/disable/revoke as data |
| 13 | [Tabletop](./13-tabletop-exercise-runner/) | Facilitator checklist + injects |
| 14 | [Metrics](./14-metrics-mttDetect-mttContain/) | MTTDetect / MTTContain |
| 15 | [AAR delivery](./15-delivery-after-action-report/) | After-action report + gate |
| 16 | [Detection promote / FP](./16-detection-promote-fp-loop/) | Stage → FP gate → prod |

## Rules

- Authorized environments only; RoE fail-closed.
- Synthetic telemetry only; label fixtures.
- ATT&CK IDs are taxonomy — not attack instructions.
- No exploit, malware, phishing-kit, or bypass code.
