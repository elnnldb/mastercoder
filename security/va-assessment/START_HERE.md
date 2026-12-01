# Start here

Goal: **hardcore mastery** of **authorized enterprise vulnerability assessment (VA) workflows** —
RoE/authorization gates, asset inventory / CMDB, discovery from probe fixtures, scan policy
profiles, authenticated vs unauth scan gates, plugin/finding catalogs, CVSS v3.1 triage,
severity SLA, scan job IR, repository/scan-zone mental models, export job/chunk sketches,
false-positive workflow, remediation tracking, compliance control maps, executive reports,
and continuous VA cadence — learn the hard way in Rust. Vendor-neutral (Tenable.sc /
Tenable Vulnerability Management as *industry vocabulary* only; no license/API keys).

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Ethics (read first)

This track is **AUTHORIZED VULNERABILITY ASSESSMENT ONLY**.

**Never:** exploit/PoC code, weaponized plugins, WAF/scanner bypass, real attack payloads,
credential dumping how-tos, or unauthorized scanning of systems you do not own / lack
written authorization for.

**Always:** findings as *metadata* (plugin id, CVE id, CVSS vector string, remediation text);
synthetic fixtures; fail-closed RoE + scope; scanner IR (jobs, policies, exports, FP, SLA).

Companion tracks: [`../appsec-assessment/`](../appsec-assessment/), [`../purple-team/`](../purple-team/), [`../controls/`](../controls/), [`../secure-sdlc/`](../secure-sdlc/).

## Session 1

```bash
cd mastercoder/security/va-assessment
make lab 00-01
# or: cargo test -p m00_va_ethics_authorization --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-va-ethics-authorization/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   ethics/RoE → inventory → discovery → policy → auth-scan gate
05–09   plugins → findings → CVSS → SLA → scan job lifecycle
10–16   repo/zone → export → FP → remediation → compliance → report → continuous VA
projects/  proof
```

Workflows index: [WORKFLOWS.md](./WORKFLOWS.md).

## Next action

Open `00-va-ethics-authorization/src/lab_00_01_roe_scan_gate.rs`, run `make lab 00-01`, blank and rebuild.
