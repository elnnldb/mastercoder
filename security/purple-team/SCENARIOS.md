# Scenario packs — what is / isn't included

Authorized purple-team scenario packs. Each pack is a **structured narrative**,
**detection opportunities**, and **controls** — never attack how-tos.

| Pack | Module | Included | NOT included |
|------|--------|----------|--------------|
| Phishing → credential | `05` | Stages as narrative; detection opportunities (mail gateway, MFA failure, impossible travel); control map (MFA, phish reporting, session revoke) | Phishing kit, lure templates that teach deception, credential harvesting code |
| Ransomware-like | `06` | Stage model (access→encrypt-like→demand as labels); backup readiness; IR gates | Ransomware source, encryptors, ransom-note generators, exploit chains |
| Insider data exfil | `07` | Synthetic DLP events; volume/destination anomaly detections | Tools to steal data, covert-channel recipes |
| Cloud token theft | `08` | IMDSv2 required hop check; short-lived / scoped token hygiene flags | IMDS abuse recipes, token-stealing malware |
| Supply-chain | `09` | Lockfile hash mismatch; unsigned CI artifact flags | Malicious package construction, CI compromise how-tos |

## Cross-links

- Assessment methodology: [`../appsec-assessment/`](../appsec-assessment/)
- Defensive controls: [`../controls/`](../controls/)
- Secure SDLC / CI: [`../secure-sdlc/`](../secure-sdlc/)
- Malware triage (defensive): [`../malware-analysis/`](../malware-analysis/)

## Ethics reminder

Offense content here is **adversary emulation for defense** in environments you
own or have written authorization for. Synthetic fixtures only.
