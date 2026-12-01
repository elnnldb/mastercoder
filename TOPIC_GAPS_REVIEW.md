# MasterCoder — topic gaps review (status after remediation)

Review originally: **2026-12-01**. Remediation pass: **2026-12-01** (same day).

Companions: [`TRACK_AUDIT.md`](./TRACK_AUDIT.md), [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md), [`GAPS_REVIEW.md`](./GAPS_REVIEW.md).

## Verdict (updated)

| Dimension | Before | After remediation |
|-----------|--------|-------------------|
| **Diagrams** | **0** mermaid/ASCII in LESSONs | **956/956** LESSONs have `## Diagram` with **ASCII ` ```text `** (no mermaid) |
| **Sketch labeling** | Unclear façades | **~148** sketch LESSONs carry `FIDELITY:` banner |
| **Thin lessons** | networking/protocols/binary/embedded/ds ~17–22 lines | Deepened (prod context + diagram + stronger checkpoints) |
| **Capstones** | 297 BRIEF-only, 0 harnesses | **6 runnable harnesses** + remaining BRIEFs |
| **Missing domains** | SQL, K8s, CI/CD, WebRTC absent | **New tracks** added (see below) |
| **Last-mile prod** | OTLP/TLS pin/secret brownout/symbolicate/FP promote open | **Wave B modules** added |

```text
  BEFORE                         AFTER
  ------                         -----
  [LESSON] no figure     --->    [LESSON]
                                   ## Diagram
                                   ```text
                                   ... ASCII ...
                                   ```

  [sketch] unlabeled     --->    > **FIDELITY:** ... not wire-compatible ...

  [projects/BRIEF only]  --->    6× cargo test harnesses (more still BRIEF)

  missing SQL/K8s/...    --->    data/sql-rdbms, systems/containers-k8s,
                                 engineering/cicd-supply-chain, networks/webrtc
```

---

## What was fixed

### 1. Text diagrams (ASCII)
- Every `LESSON.md` now includes `## Diagram` with a fenced ` ```text ` ASCII figure.
- **0** mermaid blocks (per request: text diagrams only).

### 2. Fidelity banners
- Modules with `sketch` in the path get:
  `> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible ...`

### 3. Thin LESSON deepen
- Full pass: `networks/networking`, `networks/protocols`, `systems/binary`, `systems/embedded`, `languages/ds`.

### 4. Capstone harnesses (runnable)
| Project | Run |
|---------|-----|
| `games/game-dev/projects/mini-platformer-sim` | `cargo test` |
| `networks/api-gateway/projects/token-bucket-limiter` | `cargo test` |
| `security/iam-identity/projects/jwt-validator` | `cargo test` |
| `engineering/llm-ai/projects/rag-pipeline-sim` | `cargo test` |
| `security/digital-forensics/projects/custody-ledger` | `cargo test` |
| `networks/firewall-proxy/projects/acl-compiler` | `cargo test` |

### 5. Wave B last-mile modules
| Track | Module |
|-------|--------|
| `engineering/se-arch` | `16-otlp-exporter-facade` |
| `networks/networking` | `17-tls-pin-rotation-drill` |
| `security/secrets-hsm` | `16-dual-reader-brownout` |
| `mobile/ios` | `16-crash-symbolicate-facade` |
| `mobile/android` | `16-crash-symbolicate-facade` |
| `security/purple-team` | `16-detection-promote-fp-loop` |

### 6. New domain tracks
| Track | Focus |
|-------|--------|
| [`data/sql-rdbms/`](./data/sql-rdbms/) | SQL/RDBMS → WAL → online DDL → PITR |
| [`systems/containers-k8s/`](./systems/containers-k8s/) | OCI → Pod → NetPol → HPA/RBAC |
| [`engineering/cicd-supply-chain/`](./engineering/cicd-supply-chain/) | Pipeline → SBOM/SLSA → admission |
| [`networks/webrtc/`](./networks/webrtc/) | SDP/ICE → RTP → SFU → BWE |

---

## Remaining (honest residual)

1. **Most capstones still BRIEF-only** — expand harnesses when needed.
2. **Façades remain façades** — labeled, but still not live Vault/Envoy/Tenable/GPU/cluster.
3. **Optional future tracks** still open: classical ML/CV, Windows sysprog, GraphQL, payments/ledger, dedicated load/chaos, eBPF/io_uring depth.
4. **Wave D (2026-12-01):** CBOR/Avro, Raft, QUIC/H3, NUMA/roofline, WG/IPsec, seccomp/Landlock, PQC policy, Kerberos/LDAP + short-LESSON deepen — full scorecard in [`HARDCORE_COVERAGE_REVIEW.md`](./HARDCORE_COVERAGE_REVIEW.md) (**61/61** hardcore bar).

---

## Inventory (post-fix)

| Metric | Count |
|--------|------:|
| Tracks | 55 |
| `LESSON.md` with ASCII `## Diagram` | 956 / 956 |
| Mermaid in LESSONs | 0 |
| FIDELITY banners (sketch) | ~148 |
| Runnable capstone crates | 6 |

Hub: [`README.md`](./README.md) · [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md) · [`TRACK_AUDIT.md`](./TRACK_AUDIT.md)
