# MasterCoder — topic gaps, real-world depth & diagrams review

Review date: **2026-12-01**. Scope: all **51** tracks across topic groups. Companions: [`TRACK_AUDIT.md`](./TRACK_AUDIT.md), [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md), [`GAPS_REVIEW.md`](./GAPS_REVIEW.md).

## Verdict

| Dimension | Assessment |
|-----------|------------|
| **Breadth** | Excellent — languages, mobile, systems, networks, data, media, games, security, engineering, IoT |
| **Standards spine** | Strong — 51/51 `REFERENCES.md`; every `LESSON.md` has `## Standards` |
| **Runnable labs** | Strong — ~1000+ Rust labs + C/JS/etc.; host-testable; ethics gates on security tracks |
| **Lesson depth** | **Uneven** — Dart/JS/Java/mobile deep; many C-domain + late Rust tracks are ~17–27 line templates |
| **Diagrams** | **Critical gap** — **0** ` ```mermaid ` blocks in any `LESSON.md` |
| **Capstones** | **Critical gap** — **297** `BRIEF.md`, **0** starter `Cargo.toml`/`Makefile` under `projects/` |
| **Real systems** | Mostly **in-process façades / sketches** — intentional, but under-labeled as “not production-equivalent” |

```mermaid
flowchart TB
  subgraph strong [Strong]
    L[Language tracks JS/Dart/Rust]
    S[Standards + ethics gates]
    T[Host-testable unit labs]
  end
  subgraph weak [Weak / missing]
    D[Diagrams / architecture figures]
    C[Capstone harnesses]
    R[Real exporters / appliances / devices]
    W[Written lesson depth on domain tracks]
  end
  strong --> Curriculum
  weak --> Curriculum
```

---

## Inventory (measured)

| Metric | Count |
|--------|------:|
| Tracks (`START_HERE.md`) | 51 |
| `LESSON.md` | ~886 |
| `lab_*.rs` | ~1004 |
| Capstone `BRIEF.md` | 297 |
| Capstone harnesses (`projects/**/Cargo.toml`) | **0** |
| `REFERENCES.md` | 51 |
| LESSONs with `## Standards` | 886 / 886 |
| LESSONs with mermaid diagrams | **0** |
| LESSONs mentioning diagram/architecture (prose) | ~59 |
| Modules with `*sketch*` in path (high density) | binary, protocols, ffmpeg, forensics, ip-services, pki-v2x, networking, … |

### Lesson depth tiers (median `LESSON.md` lines)

| Tier | Median lines | Tracks (examples) |
|------|-------------:|-------------------|
| Deep | 45–78 | `languages/dart`, `js`, `java`, `kotlin`, `perl`, `shell`, `mobile/*`, `sdk-libraries` |
| Thin template | 17–29 | `systems/embedded`, `languages/ds`, `languages/c`, `networks/{networking,protocols,wireless}`, `systems/{binary,re-debug}`, `media/ffmpeg`, **most late Rust domain tracks** (firewall, messaging, iam, pki, llm-ai, forensics, …) |

Thin LESSON pattern (common on C + late Rust tracks): title → one-line blurb → lab list → 2 checkpoint questions → PRIMARY standard. **Missing:** why/failure modes, sequence diagrams, worked examples in prose, anti-patterns, ops incident stories.

---

## Cross-cutting problems (ranked)

### P0 — structural

1. **No diagrams in curriculum**  
   Zero mermaid/ASCII architecture figures in LESSONs. High-cost topics (PKI/SCMS, API gateway filter chain, game loop, RAG pipeline, SMPP bind, forensics custody, OAuth flows) are prose/code-only.

2. **Capstones are placeholders**  
   Every track: `projects/*/BRIEF.md` only. No load/chaos harness, no “break under traffic” loop — contradicts hardcore LTHW for delivery modules.

3. **Sketch / façade inflation**  
   Dozens of `*-sketch*` modules teach *field catalogs* and gates without round-trip fidelity to real formats (E01, full X.509 DER, live Envoy, Vault, Tenable, wgpu). Fine if labeled; many LESSONs do not state **“not wire-compatible / not production SDK”** clearly enough.

### P1 — real-world depth

4. **Partial failure + backpressure uneven** — strongest in data-formats / some language shutdown labs; thin on Shell/Perl servers, gateway↔upstream, SMSC windowing under brownout, LLM tool loops under timeout storms.

5. **Observability stays in-process** — counters/spans façades; almost no OTLP exporter, log pipeline, or SLO burn alert lab.

6. **Mobile symbolication / ANR depth** — crash modules exist; missing dSYM/R8 mapping upload + bugreport-style triage.

7. **Security “last mile”** — attestation admission, secret rotation with stale readers, VA scanner connectors, Sigma/YARA promote-to-prod FP loops remain open ([`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md)).

8. **TLS / crypto ops realism** — policy/framing sketches exist; pin rotation, middlebox breakage, ticket lifetime, dual-reader KMS brownout need dedicated drills.

### P2 — missing topic tracks (not yet in repo)

These are common real-world domains with **no dedicated track** (some overlap exists inside other tracks):

| Missing domain | Closest existing | Gap |
|----------------|------------------|-----|
| **SQL / relational DB / migrations** | `data-systems`, Java transactions | No Postgres/MySQL wire, isolation levels, online DDL |
| **Containers / Kubernetes / scheduling** | `se-arch` platforms sketch | No Pod/Probe/HPA/NetworkPolicy labs |
| **Cloud IAM + object storage** | `iam-identity`, `secrets-hsm` | No S3/Blob consistency, IAM policy simulator depth |
| **CI/CD & supply-chain pipelines** | `secure-sdlc`, sdk publish | No full pipeline-as-code + provenance consumer |
| **Service mesh / mTLS east-west** | `api-gateway`, `pki-v2x` | No sidecar/xDS mental model track |
| **WebRTC / realtime media** | `ffmpeg`, `protocols` | No ICE/DTLS/SFU |
| **Classical ML / CV / ranking** | `llm-ai` | LLM-system only; no training/eval metrics track |
| **Consensus (Raft/Paxos)** | `data-systems` HA | No vote/log replication lab |
| **Windows / Win32 sysprog** | `sysprog` Unix | Unix-only |
| **Browser platform (beyond JS React)** | `languages/js` | No dedicated Web Perf / CWV / SW track |
| **Payments / ledger** | FIX in messaging-ext | No double-entry / idempotent capture |
| **GraphQL** | OpenAPI in sdk/gateway | No GraphQL schema/resolver lab |
| **Load / chaos engineering** | BRIEF mentions | No k6/chaos harness track |

---

## Per-group snapshot

### `languages/`
- **OK:** shutdown, resilience, observability façades on major langs; deep Dart/JS.
- **Gaps:** short LESSONs on `ds` + parts of `c`; Perl/Shell/Swift/Dart backpressure ≠ C/Kotlin; no real fuzz CI; schema cutover rare outside Java.

### `mobile/`
- **OK:** lifecycle, store delivery, crash/ANR *modules*.
- **Gaps:** symbolication pipelines; push/quota realism; KMP/desktop parity.

### `systems/`
- **OK:** signals, EINTR, binary parsers, assembly AArch64, compute sims.
- **Gaps:** short LESSONs (embedded/binary/re-debug); reactor drain; coredump CI; fuzz corpus growth; embedded OTA power-fail depth.

### `networks/`
- **OK:** breadth explosion (packets → IP services → messaging → gateway → firewall).
- **Gaps:** thinnest LESSONs in networking/protocols/wireless; L4↔L7 backpressure; live TLS; appliance dataplane; SMSC/SS7 stays synthetic (good ethically, weak for carrier ops realism).

### `data/`
- **OK:** formats, ASN.1, compression RFCs, codegen, HA sketches.
- **Gaps:** online expand/contract; DLQ/replay; registry CI gate; no SQL track.

### `media/` / `games/`
- **OK:** host-testable containers / engine core.
- **Gaps:** realtime A/V drift; GPU device-lost; rollback netcode; **no render diagrams** for pipeline/game-loop.

### `security/`
- **OK:** ethics-first; many authorized tracks (AppSec, VA, purple, forensics, IAM, PKI/V2X, secrets).
- **Gaps:** template LESSONs on newest tracks; live Vault/HSM/Tenable/admission; detection-as-code promote loop; diagrams for OAuth/FIDO/SCMS/custody.

### `engineering/` / `iot/`
- **OK:** ADR/SDK/LLM system engineering; OT edge sketch.
- **Gaps:** live model providers; SLO burn; FFI ABI freeze CI; OT partition store-and-forward; SIL proof labs stay documentary.

---

## Diagram debt (recommended mermaid set)

Add **at least one** diagram to each high-abstraction module family:

| Topic | Suggested diagram |
|-------|-------------------|
| Game loop | fixed timestep / accumulator / spiral clamp |
| API gateway | request filter chain order |
| Firewall | zone matrix + first-match ACL |
| OAuth/OIDC | auth-code sequence |
| WebAuthn | ceremony sequence |
| PKI / V2X SCMS | RA→PCA→device cert flow |
| RAG / agents | retrieve→rank→generate; plan→act→observe |
| SMPP | bind → submit_sm → DLR |
| Forensics | custody transfer + hash seal |
| LLM safety | ingress → model → egress filters |
| Data-systems | producer → topic → consumer → DLQ |
| Embedded OTA | A/B slot state machine |

---

## Recommended next waves (priority)

### Wave A — quality without new topics
1. Mermaid pack for top 20 mental-model modules (list above).
2. Expand thin LESSONs on `networks/networking`, `protocols`, `systems/binary`, `embedded`, `languages/ds` toward Dart depth (failure modes + worked example).
3. Label every `*-sketch*` LESSON with explicit **fidelity banner** (synthetic / not wire-compatible).
4. Pick **6 tracks** and implement **one** capstone harness each (not all 297).

### Wave B — real-world last mile
5. One OTLP exporter lab (Rust) reused via copy pattern.
6. TLS pin-rotation + middlebox failure drill.
7. Secret dual-reader rotation brownout vs `secrets-hsm`.
8. Mobile symbolication façade (mapping file → stack resolve).

### Wave C — new tracks (if expanding breadth)
9. `data/sql-rdbms/` (isolation, WAL, online DDL sketches).
10. `systems/containers-k8s/` (Pod/Probe/NetworkPolicy host IR).
11. `engineering/cicd-supply-chain/` (pipeline + provenance consumer).
12. `networks/webrtc/` or deepen media with ICE/SFU sketch.

---

## What is *not* a problem

- Domain language policy (Rust/C/C++) is consistent.
- Ethics boundaries on offensive-adjacent tracks are clear and appropriate.
- Host-testable design (no GPU/device/Tenable license required) is a feature for CI.
- Standards citations are systematically present.

---

## Hub links

- [`README.md`](./README.md) · [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md) · [`TRACK_AUDIT.md`](./TRACK_AUDIT.md) · [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md) · [`GAPS_REVIEW.md`](./GAPS_REVIEW.md)
