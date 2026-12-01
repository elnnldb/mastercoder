# Start here

Goal: **hardcore mastery** of **authorized digital forensics** — legal authority & RoE, chain of custody, evidence hashing, imaging *models*, partition/FS metadata sketches, timeline, carving bounds, memory artifact *structures*, PCAP field extract, browser/log catalogs, Volatility mental model, findings, export integrity — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **AUTHORIZED FORENSICS / DEFENSE ONLY**.

**Never:** unauthorized acquisition against systems you do not own or lack written authority for; real malware samples; exploit PoCs; attack playbooks; live “grab evidence from production” recipes outside a lawful engagement.

**Always:** synthetic fixtures / invented byte structures; chain of custody; hashing; imaging *models*; filesystem metadata parse sketches; timeline; memory artifact *structures*; network PCAP field extract; browser/artifact catalogs; reporting; export integrity seals.

Companion tracks: [`../malware-analysis/`](../malware-analysis/), [`../purple-team/`](../purple-team/), [`../appsec-assessment/`](../appsec-assessment/), [`../va-assessment/`](../va-assessment/).

## Session 1

```bash
cd mastercoder/security/digital-forensics
make lab 00-01
# or: cargo test -p m00_forensics_ethics_authorization --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-forensics-ethics-authorization/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–02   ethics/RoE → custody → bag hash
03–07   image/MBR-GPT → FAT → NTFS MFT → ext inode
08–11   timeline → carving → memory procs → memory net
12–17   PCAP → browser → logs → Volatility map → findings → export seal
projects/  proof
```

## Next action

Open `00-forensics-ethics-authorization/src/lab_00_01_legal_authority_gate.rs`, run `make lab 00-01`, blank and rebuild.
