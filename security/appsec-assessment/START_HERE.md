# Start here

Goal: **hardcore mastery** of **authorized** application security assessment
methodology for defenders — in **Rust**.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

**Ethics:** You only assess systems you own or have written authorization for.

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green (`cargo test` / `make lab`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/security/appsec-assessment
make lab 00-01
# or: cargo test -p m00_ethics_authorization --lib
```

Confirm the RoE gate fails closed without authorization — then continue.

## Path

```
00–05   ethics/RoE, scoping, phases, fixture recon, OWASP map, findings
06–11   HTTP fixtures, authz gaps, input/session hygiene, abuse cases, CVSS
12–15   evidence, reports, retest, program metrics
16–19   vuln mechanism catalogs (core / auth / API) + WSTG coverage map
projects/  proof
```

Catalog index: [VULN_CATALOG.md](./VULN_CATALOG.md).

Companion tracks: [`../controls/`](../controls/), [`../secure-sdlc/`](../secure-sdlc/).

## Next action

Open `00-ethics-authorization/src/lab_00_01_roe_gate.rs`, run green, then wipe and rebuild.
