# Standards & references — Authorized purple team

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-ethics-authorization-purple` | **PTES**; org RoE practice | Fail-closed authorization |
| `01-kill-chain-mental-model` | **Lockheed Martin Cyber Kill Chain** | Mental model / state machine |
| `02-attck-matrix-catalog` | **MITRE ATT&CK** | Tactic → technique taxonomy |
| `03-red-methodology-phases` | **PTES** | Authorized phases; no exploits |
| `04-blue-detection-engineering` | Detection eng practice; Sigma-like fields | Synthetic logs only |
| `05-scenario-phishing-credential` | ATT&CK (Initial Access / Credential Access) | Narrative + controls — no kits |
| `06-scenario-ransomware-like` | **NIST SP 800-61**; backup/IR practice | Stage model — no ransomware code |
| `07-scenario-insider-data-exfil` | DLP / data protection practice; ATT&CK Exfiltration | Fixture detections |
| `08-scenario-cloud-token-theft` | Cloud IMDS / token hygiene (industry) | IMDSv2 checks — no theft how-to |
| `09-scenario-supply-chain` | Supply-chain integrity; SLSA-like ideas | Dep/CI detections |
| `10-attack-path-graph` | ATT&CK path mapping | Nodes=assets, edges=technique IDs |
| `11-purple-loop-inject-detect` | Purple-team practice | Fixture inject → detect |
| `12-containment-playbook` | **NIST SP 800-61** containment | Isolate/disable/revoke as data |
| `13-tabletop-exercise-runner` | IR tabletop practice; NIST 800-61 | Facilitator + injects |
| `14-metrics-mttDetect-mttContain` | **NIST CSF**; SOC metrics practice | MTTD / MTTC |
| `15-delivery-after-action-report` | NIST SP 800-61 lessons learned | AAR completeness |
| `16-detection-promote-fp-loop` | Detection eng practice; Sigma-like lifecycle | Stage → FP gate → prod |

Primary anchors: **MITRE ATT&CK**, **NIST SP 800-61**, **Cyber Kill Chain**, **PTES**, **NIST Cybersecurity Framework (CSF)**.
