# 05 — Scenario: phishing → credential (narrative)

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Narrative + detections + controls. Never phishing-kit construction.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `05-01` — Structured narrative + detection opportunities (`lab_05_01_scenario_narrative`)
- `05-02` — Controls mapped to narrative stages (`lab_05_02_controls_map`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Standards

- **PRIMARY:** ATT&CK Initial Access / Credential Access — narrative only, no phishing kits
- See also track [REFERENCES.md](../REFERENCES.md)
