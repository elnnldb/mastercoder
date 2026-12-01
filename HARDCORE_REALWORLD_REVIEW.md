# MasterCoder — advanced / hardcore / real-world review

Review date: **2026-12-01** (Wave M remediation). Tracks: **82**.

Companions: [`HARDCORE_COVERAGE_REVIEW.md`](./HARDCORE_COVERAGE_REVIEW.md) (structural bar) · canvas: `mastercoder-hardcore-realworld-review`.

## Verdict

**Structural hardcore: pass. P0 TOY depth debt: cleared. Advanced real-world problem solving: B (was C+).**

| Criterion | Grade | Evidence |
|-----------|------:|----------|
| Advanced (beyond tutorials) | **B+** | Former TOY tracks now SOLID/DEEP algorithms; DEEP exemplars retained |
| Hardcore (LTHW wipe/rebuild + failure modes) | **A−** | Structural 80/80; P0 medians 80–117 LOC with named failure modes |
| Real-world problem solving | **B+** | P0 façades cleared; residual &lt;25 LOC labs cleared; runnable harnesses **~75**; BRIEF-only still majority |
| Standards / ethics grounding | **A−** | `REFERENCES` + dual-use banners strong on sensitive tracks |

```text
  STRUCTURAL BAR (docs + ≥14 mods + diagrams)     ████████████  PASS
  LAB SUBSTANCE (algorithms + failure modes)      ██████████░░  STRONG (P0 cleared)
  CAPSTONE PROOFS (adversarial harnesses)         ██████░░░░░░  IMPROVED (58 runnable)
  FORMER TOY WAVES E–H (web2/chain/docker/…)      ██████████░░  SOLID/DEEP
```

## Method

- Median **lab LOC** per track (`.rs` / `.c` and peers), excluding `target/` / `.lab_bin/`.
- Tiers: **DEEP** ≥55 · **SOLID** 35–54 · **THIN** 15–34 · **TOY** &lt;15.
- Heuristic assert-toy: very short labs or assert-only wrappers without control flow.

## P0 remediation results (Wave M)

Former TOY tracks deepened to hardcore algorithms (fail-closed paths, multi-case tests):

| Track | Med LOC (before → after) | Substance now |
|-------|-------------------------:|---------------|
| `engineering/web2` | 2 → **84** | Origin/SameSite, CSRF timing-eq, CORS preflight, session/cache/ETag gates |
| `security/blockchain` | 2 → **117** | Merkle proofs, UTXO double-spend, PoW/PoS façades, reorg depth |
| `security/smart-contracts` | 2 → **104.5** | Reentrancy guard, CEI trace, ERC-20 invariants, proxy admin |
| `engineering/ml-cv` | 2 → **104.5** | Confusion/F1, k-means step, IoU/NMS, model card gates |
| `systems/windows-sysprog` | 2 → **84** | Path jail, ACL deny-first, handle generation, PE caps |
| `engineering/chaos-load` | 3 → **84** | Hist percentiles, bulkhead, retry-storm budget, breaker under load |
| `data/ledger-payments` | 6 → **116.5** | Multi-leg balanced post, intent SM, settlement/recon, audit chain |
| `systems/docker` | 11 → **84** | Cache keys, digest pin, compose deps, mount/port hardened policy |
| `systems/unix-programming` *(was THIN)* | ~28 → **80.5** | Real POSIX open/read/write/lseek/dup2/fcntl on `mkstemp` |

**TOY count after Wave M: 0** (P0 list cleared). All nine tracks: **0 labs &lt;25 LOC**.

### Exemplars (unchanged DEEP spine)

| Track | Med LOC | Why |
|-------|--------:|-----|
| `engineering/sdk-libraries` | 71 | Library craft, SemVer, FFI |
| `networks/ip-services` | 70.5 | Wire-semantic goldens |
| `security/appsec-assessment` | 67 | WSTG / vuln catalogs |
| `data/sql-rdbms` | 67.5 | Isolation / MVCC / WAL IR |
| `networks/firewall-proxy` | 60.5 | ACL / upstream pool |
| `engineering/error-handling` | ~74 | Result/errno/envelopes/breakers |

## What “real-world problem solving” must mean here

A lab qualifies only if it has **all** of:

1. **A concrete problem** with hostile or partial inputs (not a renamed bool).
2. **An algorithm or state machine** the learner can wipe and rebuild.
3. **Named failure modes** (EINTR, short write, deny path, poison length, race window).
4. **Assertable gates** that would catch a production regression.

## Capstones

| Metric | Count |
|--------|------:|
| `BRIEF.md` under `projects/` | 375 |
| With nearby runnable code | **~75** |
| BRIEF-only | ~301 |

Wave M–O converted priority BRIEF harnesses across firewall/api-gateway/sql, crypto/secrets, messaging/WebRTC/IP services, LLM, and SDK tracks. Residual `lab_*.rs` &lt;25 LOC cleared (Wave O). Remaining BRIEF-only are stretch goals — labs are the hardcore proof.

## Raised hardcore bar (enforce)

1. Domain tracks: **median lab LOC ≥ 40**; **&lt;10%** labs under 25 LOC.
2. Every module: **≥1 failure-mode case** (timeout, poison, partial, deny).
3. Capstone: **runnable harness** preferred; BRIEF alone ≠ hardcore complete.
4. New topics must ship at **SOLID** depth on day one.

## Remaining work (P1/P2)

| Pri | Action |
|-----|--------|
| **P1** | Continue converting remaining ~301 BRIEF-only capstones → runnable harnesses |
| **P1** | ~~Spot-check residual assert-toys~~ **done (Wave O: 0 labs &lt;25 LOC)** |
| **P2** | Cross-track incident drills on DEEP tracks |
| **P2** | CI gate: median LOC + fail if TOY regressions |

## Policy implication

Topic checklist coverage without problem density is rejected. Each module should hurt when wrong (short I/O, bad cache key, double-spend, reentrancy, ACL deny, CSRF mismatch) and go green only when the real invariant holds.

## Wave N note

Added `security/otp-captcha` at SOLID depth (RFC HOTP/TOTP vectors + defensive CAPTCHA). Companion to `security/iam-identity` MFA step-up.

## Wave O note

P1 pass: cleared residual thin labs repo-wide; added runnable harnesses for crypto nonce/manifest, secrets KV/rotation, messaging dedup/webhook/AMQP, WebRTC ICE/RTP/BWE, DNS/NTP, LLM safety/cost, SDK HTTP/OpenAPI IR.

## Wave P note

Added `systems/runtime-debug` (SOLID) for authorized PID-attach SMs, stack unwind/symbolicate, core/minidump, Valgrind memcheck/leaks, ASan/TSan parse, dump redaction. Companion to `systems/re-debug`.
