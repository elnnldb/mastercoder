# Start here

Goal: **hardcore mastery** of defensive security for engineers — code, network, data —
in **Rust**.

For lifecycle **process + CI gates** (requirements → STRIDE → SAST/SBOM/secrets →
attestation → vuln SLA), see sibling track [`../secure-sdlc/`](../secure-sdlc/).
This track is broader **controls**; that one institutionalizes the SDLC.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green (`cargo test` / `make lab`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/security/controls
make lab 00-01
# or: cargo test -p m00_threat_modeling --lib
```

## Path

```
00–05   threat model, SDL, injection defense, auth, secrets, memory-safe
06–11   SBOM, TLS, ACL, rate-limit, classification, encryption
12–17   privacy, audit, XP tests, IR, compliance, secure release
projects/  proof
```

## Next action

Open `00-threat-modeling/src/lab_00_01_stride_assets.rs`, run green, then wipe and rebuild.
