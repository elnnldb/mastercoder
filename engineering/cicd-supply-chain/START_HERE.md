# Start here

Goal: **hardcore mastery** of **CI/CD & software supply-chain engineering** —
pipelines as code, fail-closed gates, digests, SBOM, provenance, Sigstore
structure, admission, secret scan, SemVer breaks, runners, matrix, cache scope,
OIDC, canary, rollback — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without real cloud CI accounts**. Real GitHub
Actions / Sigstore / cluster admission are industry references — labs use
fixtures/mocks.

**Safety:** verification and policy *defense* only — never bypass cookbooks.

## Session 1

```bash
cd mastercoder/engineering/cicd-supply-chain
make lab 00-01
# or: cargo test -p m00_cicd_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-cicd-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → stages IR → digest/attest → SBOM → SLSA
05–09   Sigstore → admission → secrets → SemVer → runners
10–15   matrix → cache → OIDC → canary → rollback → provenance consumer
projects/  proof
```

## Next action

Open `00-cicd-mindset/src/lab_00_01_pipeline_as_code.rs`, run `make lab 00-01`, blank and rebuild.
