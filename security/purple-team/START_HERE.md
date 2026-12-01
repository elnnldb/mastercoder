# Start here

Goal: **hardcore mastery** of **authorized purple team / adversarial simulation for defense** — RoE, kill-chain mental models, ATT&CK catalogs, red methodology phases (no exploits), blue detection on synthetic telemetry, scenario packs (narrative + detections + controls), attack-path graphs, purple inject→detect loops, containment playbooks, tabletop runners, MTTD/MTTC metrics, and after-action reports — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **AUTHORIZED PURPLE TEAM / DEFENSE ONLY**.

**Never:** exploit/PoC code, payloads, shellcode, ransomware/malware source, phishing kits, credential-cracking how-tos, WAF/EDR bypass cookbooks, or step-by-step compromise recipes.

**Always:** ATT&CK as taxonomy; synthetic telemetry you invent; detect → contain → eradicate → recover; scenario narratives + detection opportunities + controls; authorized red methodology without exploit code.

Companion tracks: [`../appsec-assessment/`](../appsec-assessment/), [`../controls/`](../controls/), [`../secure-sdlc/`](../secure-sdlc/), [`../malware-analysis/`](../malware-analysis/).

## Session 1

```bash
cd mastercoder/security/purple-team
make lab 00-01
# or: cargo test -p m00_ethics_authorization_purple --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-ethics-authorization-purple/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   ethics/RoE → kill-chain → ATT&CK catalog → red phases (authorized)
04–09   blue detection → scenario packs (phish/ransom/insider/cloud/supply)
10–15   attack-path graph → purple loop → containment → tabletop → metrics → AAR
projects/  proof
```

Scenarios index: [SCENARIOS.md](./SCENARIOS.md).

## Next action

Open `00-ethics-authorization-purple/src/lab_00_01_roe_gate.rs`, run `make lab 00-01`, blank and rebuild.
