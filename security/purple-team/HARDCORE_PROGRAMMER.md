# Hardcore programmer alignment — Authorized purple team

Not “learn to hack.” **Own adversarial simulation for defense** — RoE, kill-chain mental models, ATT&CK catalogs, authorized red phases, blue detection on synthetic logs, scenario packs, attack-path graphs, purple inject→detect, containment playbooks, tabletops, metrics, AARs.

## Ethics wall

| Allowed | Forbidden |
|---------|-----------|
| ATT&CK technique IDs as taxonomy | Exploit / PoC / payload / shellcode |
| Kill-chain / attack-path state machines | Ransomware / malware source |
| Synthetic telemetry events YOU invent | Phishing kit construction |
| Defense playbooks (detect→contain→eradicate→recover) | Credential stuffing/cracking how-tos |
| Scenario narrative + detections + controls | WAF/EDR bypass cookbooks |
| Authorized red methodology without exploits | Step-by-step compromise recipes |
| Purple loop: fixture → detection → IR | Real unauthorized testing |

## How the pieces fit

```
00 Ethics/RoE ──► 01 Kill-chain ──► 02 ATT&CK catalog ──► 03 Red phases
        │
        └──── 04 Blue detection ──► 05–09 Scenario packs
                              │
         10 Attack-path ──► 11 Purple loop ──► 12 Containment
                              │
         13 Tabletop ──► 14 Metrics ──► 15 AAR delivery
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Authorization | 00, 03 | Fail-closed RoE; engagement type |
| Mental models | 01, 02, 10 | Kill-chain SM + ATT&CK + path graph |
| Blue / detect | 04, 11 | Rule fires on synthetic fixtures |
| Scenarios | 05–09 | Narrative + detections + controls only |
| IR / delivery | 12–15 | Playbook → tabletop → MTTD/MTTC → AAR |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
