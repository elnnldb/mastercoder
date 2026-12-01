# MasterCoder — advanced / hardcore / real-world review

Review date: **2026-12-01**. Tracks: **80** (structural count; depth review still applies to TOY/THIN).

Companions: [`HARDCORE_COVERAGE_REVIEW.md`](./HARDCORE_COVERAGE_REVIEW.md) (structural bar) · canvas: `mastercoder-hardcore-realworld-review`.

## Verdict

**Structural hardcore: pass. Advanced real-world problem solving: mixed — not yet.**

| Criterion | Grade | Evidence |
|-----------|------:|----------|
| Advanced (beyond tutorials) | **B−** | ~20 DEEP tracks teach production IR; Wave E–H often name concepts only |
| Hardcore (LTHW wipe/rebuild + failure modes) | **B** | Structural 71/71; lab substance uneven |
| Real-world problem solving | **C+** | ~16% labs are assert-toys; **334 / 366** project BRIEFs lack runnable code |
| Standards / ethics grounding | **A−** | `REFERENCES` + dual-use banners strong on sensitive tracks |

```text
  STRUCTURAL BAR (docs + ≥14 mods + diagrams)     ████████████  PASS
  LAB SUBSTANCE (algorithms + failure modes)      ███████░░░░░  MIXED
  CAPSTONE PROOFS (adversarial harnesses)         ████░░░░░░░░  WEAK
  RECENT WAVES E–H (web2/chain/docker/…)          ██░░░░░░░░░░  FAIL depth
```

## Method

- Median **lab LOC** per track (`.rs` / `.c` and peers), excluding `target/` / `.lab_bin/`.
- Tiers: **DEEP** ≥55 · **SOLID** 35–54 · **THIN** 15–34 · **TOY** &lt;15.
- Heuristic assert-toy: very short labs or assert-only wrappers without control flow.

## Depth distribution

| Tier | Tracks | Meaning |
|------|-------:|---------|
| DEEP | 20 | Production-grade IR / catalogs / protocol goldens |
| SOLID | 26 | Credible algorithms; keep raising failure-mode density |
| THIN | 11 | Concepts present; weak multi-case problem solving |
| TOY | **8** | **Fail** advanced / real-world bar |

### Exemplars that already meet the bar

| Track | Med LOC | Why |
|-------|--------:|-----|
| `engineering/sdk-libraries` | 71 | Library craft, SemVer, FFI |
| `networks/ip-services` | 70.5 | Wire-semantic goldens |
| `security/appsec-assessment` | 67 | WSTG / vuln catalogs with detect+fix rows |
| `data/sql-rdbms` | 67.5 | Isolation / MVCC / WAL IR |
| `networks/firewall-proxy` | 60.5 | ACL / upstream pool algorithms |
| `systems/sysprog` | 52 | Fork / EINTR / reactor failure modes |

### TOY tracks (P0 deepen — do not add more tracks first)

| Track | Med LOC | Failure | Required substance |
|-------|--------:|---------|-------------------|
| `engineering/web2` | 2 | One-line CSRF/CORS predicates | Request fixtures, SameSite matrix, preflight tables |
| `security/blockchain` | 2 | Bool façades | Merkle inclusion proofs, UTXO double-spend cases |
| `security/smart-contracts` | 2 | CEI named not simulated | Host reentrancy call-stack + ERC-20 invariant checks |
| `engineering/ml-cv` | 2 | Stub returns | Confusion→F1; IoU/NMS on box lists |
| `systems/windows-sysprog` | 2 | Vocabulary only | Path canonicalize + ACL allow/deny tables |
| `engineering/chaos-load` | 3 | Profile names | Arrival/backoff budgets, bulkhead admission |
| `data/ledger-payments` | 6 | Thin journals | Multi-leg post + settlement/recon failures |
| `systems/docker` | 11 | Thin IR | Cache DAG, digest pin policy, compose health DAG |

**Also THIN and under-powered for “Unix programming” claims:** `systems/unix-programming` (med ≈28) still uses status-bit demos instead of real `open`/`read`/`write` loops — deepen after P0.

## What “real-world problem solving” must mean here

A lab qualifies only if it has **all** of:

1. **A concrete problem** with hostile or partial inputs (not a renamed bool).
2. **An algorithm or state machine** the learner can wipe and rebuild.
3. **Named failure modes** (EINTR, short write, deny path, poison length, race window).
4. **Assertable gates** that would catch a production regression.

Counter-example (fails the bar):

```rust
pub fn csrf_ok(a:&str,b:&str)->bool{ !a.is_empty() && a==b }
```

Positive pattern (passes): multi-member upstream pick with unhealthy skips — see `networks/firewall-proxy` `UpstreamPool::next`.

## Capstones

| Metric | Count |
|--------|------:|
| `BRIEF.md` under `projects/` | 366 |
| With nearby runnable code | ~32 |
| BRIEF-only | ~334 |

BRIEF-only is fine as a stretch goal **after** module labs are SOLID — it is not proof of hardcore delivery today.

## Raised hardcore bar (adopt)

1. Domain tracks: **median lab LOC ≥ 40**; **&lt;10%** labs under 25 LOC.
2. Every module: **≥1 failure-mode case** (timeout, poison, partial, deny).
3. Capstone: **runnable harness** with adversarial inputs — BRIEF alone insufficient for “hardcore complete.”
4. Prefer deepening the 8 TOY tracks before new topics; if a topic is required, ship at **SOLID** depth (median lab LOC ≥40, failure modes) — e.g. Wave I `networks/rpc`.

## Remediation order

| Pri | Action |
|-----|--------|
| **P0** | Deepen 8 TOY tracks → SOLID (≥35 median LOC) with multi-case scenarios |
| **P0** | Replace predicate labs with algorithms that encode failure modes |
| **P1** | Upgrade `systems/unix-programming` to real FD I/O loops |
| **P1** | Convert top 20 BRIEF-only capstones into runnable harnesses |
| **P2** | Add cross-track incident drills to DEEP tracks |
| **P2** | Enforce raised bar in CI / track audit |

## Policy implication

Stop optimizing for **topic checklist coverage**. Optimize for **problem density**: each module should hurt when wrong (short I/O, bad cache key, double-spend, reentrancy, ACL deny) and go green only when the real invariant holds.

## Wave L note

Added `engineering/error-handling` at SOLID depth (median lab LOC ~74). **Does not** clear the eight P0 TOY deepen items above — topic was required; shipped at SOLID per policy.
