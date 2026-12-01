# Start here

Goal: **hardcore mastery** of Application Security through the **Secure Software Development Lifecycle**
(requirements → design → implement → verify → release → respond) in **Rust**.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Overlap with `../security/`

| Track | Focus |
|-------|--------|
| **`secure-sdlc/` (this)** | Lifecycle **process + gates**: stories, STRIDE engine, SAST/SBOM/secrets gates, CI aggregator, attestation, vuln SLA, training metrics |
| [`../security/`](../security/) | Broader **defensive controls**: injection defense, sessions, TLS/ACL, privacy, compliance mapping |

Do both. Start here if you need to **institutionalize** AppSec in the pipeline; use `security/` to deepen individual controls.

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green (`cargo test` / `make lab`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/secure-sdlc
make lab 00-01
# or: cargo test -p m00_appsec_mindset --lib
```

## Path

```
00–03   mindset, requirements, STRIDE, design review
04–08   SAST, SBOM/CVE, secrets, coding gates, RBAC design
09–12   crypto gates, DAST headers, review scoring, negative tests
13–16   CI aggregator, attestation, vuln SLA, training metrics
projects/  proof
```

## Next action

Open `00-appsec-mindset/src/lab_00_01_cia_triad.rs`, run green, then wipe and rebuild.
