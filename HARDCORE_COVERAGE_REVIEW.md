# MasterCoder — hardcore coverage review (end-to-end)

Review date: **2026-12-01**. Tracks audited: **82** (Wave M — P0 TOY deepen).

Companions: [`TRACK_AUDIT.md`](./TRACK_AUDIT.md) · [`TOPIC_GAPS_REVIEW.md`](./TOPIC_GAPS_REVIEW.md) · [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md) · [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md) · [`HARDCORE_REALWORLD_REVIEW.md`](./HARDCORE_REALWORLD_REVIEW.md).

## Verdict

| Metric | Value |
|--------|------:|
| Tracks | **79** |
| Structural **HARDCORE** bar | **82/82** (Wave L: error-handling @ SOLID; Wave K retained) |
| LESSONs with ASCII `## Diagram` | 100% |
| LESSONs with `## Standards` | 100% |
| Dual-use ethics/RoE | malware / purple / VA / DPI / appsec / forensics / smart-contracts / docker |
| Runnable capstone harness crates | 28 |

### Hardcore bar

1. ≥14 modules with filled reference labs + tests (LTHW wipe-rebuild)
2. Every `LESSON.md` has ASCII `## Diagram` + `## Standards`
3. `REFERENCES.md` + `HARDCORE_PROGRAMMER.md` + `LEARN_THE_HARD_WAY.md`
4. Median LESSON depth ≥32 lines; short LESSONs (<35 lines) ≤ ~25% of modules
5. Domain tracks Rust/C/C++; defensive dual-use ethics where required

```text
  START_HERE → LTHW → HARDCORE map → REFERENCES
       │
       ▼
  NN-module/  LESSON (Diagram+Standards) + green reference labs
       │
       ▼
  projects/   BRIEF (± harness)
```

## Wave D remediation (this pass)

| Track | Module | Why |
|-------|--------|-----|
| `data/data-formats` | `21-cbor-minimal`, `22-avro-schema-sketch` | CBOR + Avro schema IR |
| `data/data-systems` | `18-raft-consensus-sketch` | Raft vote / log-match |
| `networks/protocols` | `16-quic-http3-sketch` | QUIC/HTTP3 |
| `systems/compute` | `16-numa-roofline-sketch` | NUMA + roofline |
| `networks/networking` | `18-wireguard-ipsec-sketch` | WG + IPsec SA model |
| `systems/sysprog` | `17-seccomp-landlock-sketch` | seccomp + Landlock |
| `security/crypto` | `20-pqc-migration-mindset` | PQC hybrid policy |
| `security/iam-identity` | `18-kerberos-ldap-sketch` | Kerberos + LDAP→RBAC |
| `languages/c`, `media/ffmpeg`, `networks/wireless`, `systems/re-debug`, `data/sql-rdbms` | LESSON deepen | Short-lesson depth bar |
| `languages/ds` | lib.rs banners | Clarify filled LTHW refs |

## Per-track scorecard

| Track | Mods | Labs≈ | Diagram | Standards | Med | Short | Harness | Tier |
|-------|-----:|------:|---------|-----------|----:|------:|--------:|------|
| `data/compression/` | 16 | 32 | 16/16 | 16/16 | 49 | 0 | 0 | **HARDCORE** |
| `data/data-formats/` | 23 | 51 | 23/23 | 23/23 | 48 | 0 | 0 | **HARDCORE** |
| `data/data-systems/` | 19 | 39 | 19/19 | 19/19 | 46 | 0 | 0 | **HARDCORE** |
| `data/fast-query-parsers/` | 17 | 34 | 17/17 | 17/17 | 62 | 0 | 6 | **HARDCORE** |
| `data/ledger-payments/` | 14 | 28 | 14/14 | 14/14 | 116 | 0 | 1 | **HARDCORE**|
| `data/schema-codegen/` | 16 | 32 | 16/16 | 16/16 | 54 | 0 | 0 | **HARDCORE** |
| `data/sql-rdbms/` | 16 | 32 | 16/16 | 16/16 | 40 | 0 | 0 | **HARDCORE** |
| `engineering/async-parallel/` | 14 | 28 | 14/14 | 14/14 | 66 | 0 | 1 | **HARDCORE** |
| `engineering/error-handling/` | 14 | 28 | 14/14 | 14/14 | 74 | 0 | 1 | **HARDCORE** |
| `engineering/bdd/` | 14 | 28 | 14/14 | 14/14 | 61 | 0 | 1 | **HARDCORE** |
| `engineering/extreme-programming/` | 14 | 28 | 14/14 | 14/14 | 61 | 0 | 1 | **HARDCORE** |
| `engineering/chaos-load/` | 14 | 28 | 14/14 | 14/14 | 84 | 0 | 1 | **HARDCORE**|
| `engineering/cicd-supply-chain/` | 16 | 32 | 16/16 | 16/16 | 42 | 0 | 0 | **HARDCORE** |
| `engineering/health-monitoring/` | 17 | 34 | 17/17 | 17/17 | 40 | 0 | 6 | **HARDCORE** |
| `engineering/llm-ai/` | 18 | 36 | 18/18 | 18/18 | 38 | 1 | 1 | **HARDCORE** |
| `engineering/ml-cv/` | 14 | 28 | 14/14 | 14/14 | 104 | 0 | 1 | **HARDCORE**|
| `engineering/sdk-libraries/` | 17 | 34 | 17/17 | 17/17 | 57 | 0 | 0 | **HARDCORE** |
| `engineering/se-arch/` | 17 | 34 | 17/17 | 17/17 | 49 | 0 | 0 | **HARDCORE** |
| `engineering/unified-logging/` | 17 | 34 | 17/17 | 17/17 | 44 | 0 | 0 | **HARDCORE** |
| `engineering/web2/` | 14 | 28 | 14/14 | 14/14 | 84 | 0 | 1 | **HARDCORE**|
| `games/game-dev/` | 18 | 36 | 18/18 | 18/18 | 38 | 2 | 1 | **HARDCORE** |
| `iot/iot-ot/` | 18 | 36 | 18/18 | 18/18 | 50 | 0 | 0 | **HARDCORE** |
| `languages/c/` | 20 | 162 | 20/20 | 20/20 | 36 | 5 | 0 | **HARDCORE** |
| `languages/cpp/` | 19 | 38 | 19/19 | 19/19 | 42 | 0 | 0 | **HARDCORE** |
| `languages/dart/` | 20 | 137 | 20/20 | 20/20 | 89 | 0 | 0 | **HARDCORE** |
| `languages/ds/` | 19 | 57 | 19/19 | 19/19 | 57 | 0 | 0 | **HARDCORE** |
| `languages/java/` | 18 | 103 | 18/18 | 18/18 | 75 | 0 | 0 | **HARDCORE** |
| `languages/js/` | 23 | 77 | 23/23 | 23/23 | 54 | 0 | 0 | **HARDCORE** |
| `languages/kotlin/` | 17 | 103 | 17/17 | 17/17 | 74 | 0 | 0 | **HARDCORE** |
| `languages/perl/` | 15 | 60 | 15/15 | 15/15 | 71 | 0 | 0 | **HARDCORE** |
| `languages/python/` | 20 | 80 | 20/20 | 20/20 | 46 | 0 | 0 | **HARDCORE** |
| `languages/rust/` | 22 | 72 | 22/22 | 22/22 | 45 | 0 | 0 | **HARDCORE** |
| `languages/shell/` | 14 | 56 | 14/14 | 14/14 | 71 | 0 | 0 | **HARDCORE** |
| `languages/swift/` | 16 | 576 | 16/16 | 16/16 | 46 | 0 | 0 | **HARDCORE** |
| `languages/zig/` | 15 | 30 | 15/15 | 15/15 | 46 | 0 | 0 | **HARDCORE** |
| `media/ffmpeg/` | 17 | 136 | 17/17 | 17/17 | 38 | 0 | 0 | **HARDCORE** |
| `mobile/android/` | 17 | 147 | 17/17 | 17/17 | 77 | 0 | 0 | **HARDCORE** |
| `mobile/flutter/` | 20 | 114 | 20/20 | 20/20 | 60 | 0 | 0 | **HARDCORE** |
| `mobile/ios/` | 17 | 621 | 17/17 | 17/17 | 76 | 0 | 0 | **HARDCORE** |
| `networks/api-gateway/` | 18 | 36 | 18/18 | 18/18 | 38 | 0 | 1 | **HARDCORE** |
| `networks/dpi-pipeline/` | 17 | 34 | 17/17 | 17/17 | 37 | 0 | 6 | **HARDCORE** |
| `networks/enterprise-wire/` | 16 | 33 | 16/16 | 16/16 | 46 | 0 | 1 | **HARDCORE** |
| `networks/firewall-proxy/` | 16 | 32 | 16/16 | 16/16 | 38 | 1 | 1 | **HARDCORE** |
| `networks/ip-services/` | 16 | 32 | 16/16 | 16/16 | 40 | 1 | 0 | **HARDCORE** |
| `networks/messaging/` | 16 | 32 | 16/16 | 16/16 | 39 | 1 | 0 | **HARDCORE** |
| `networks/messaging-ext/` | 17 | 34 | 17/17 | 17/17 | 38 | 1 | 0 | **HARDCORE** |
| `networks/networking/` | 26 | 208 | 26/26 | 26/26 | 56 | 0 | 0 | **HARDCORE** |
| `networks/p2p/` | 14 | 28 | 14/14 | 14/14 | 64 | 0 | 1 | **HARDCORE** |
| `networks/protocols/` | 17 | 136 | 17/17 | 17/17 | 51 | 0 | 0 | **HARDCORE** |
| `networks/rpc/` | 14 | 28 | 14/14 | 14/14 | 47 | 0 | 1 | **HARDCORE** |
| `networks/socket-programming/` | 16 | 32 | 16/16 | 16/16 | 40 | 0 | 0 | **HARDCORE** |
| `networks/webrtc/` | 16 | 32 | 16/16 | 16/16 | 43 | 0 | 0 | **HARDCORE** |
| `networks/wireless/` | 14 | 112 | 14/14 | 14/14 | 38 | 1 | 0 | **HARDCORE** |
| `security/appsec-assessment/` | 20 | 41 | 20/20 | 20/20 | 51 | 0 | 0 | **HARDCORE** |
| `security/blockchain/` | 14 | 28 | 14/14 | 14/14 | 117 | 0 | 1 | **HARDCORE**|
| `security/controls/` | 18 | 36 | 18/18 | 18/18 | 49 | 0 | 0 | **HARDCORE** |
| `security/crypto/` | 21 | 42 | 21/21 | 21/21 | 48 | 0 | 0 | **HARDCORE** |
| `security/digital-forensics/` | 18 | 36 | 18/18 | 18/18 | 41 | 0 | 1 | **HARDCORE** |
| `security/iam-identity/` | 19 | 38 | 19/19 | 19/19 | 41 | 2 | 1 | **HARDCORE** |
| `security/ip-ai-protection/` | 17 | 34 | 17/17 | 17/17 | 43 | 0 | 0 | **HARDCORE** |
| `security/malware-analysis/` | 16 | 32 | 16/16 | 16/16 | 40 | 0 | 0 | **HARDCORE** |
| `security/pki-v2x/` | 17 | 34 | 17/17 | 17/17 | 41 | 1 | 0 | **HARDCORE** |
| `security/purple-team/` | 17 | 34 | 17/17 | 17/17 | 38 | 2 | 0 | **HARDCORE** |
| `security/sca-oss-risk/` | 17 | 34 | 17/17 | 17/17 | 40 | 0 | 0 | **HARDCORE** |
| `security/secrets-hsm/` | 17 | 34 | 17/17 | 17/17 | 39 | 1 | 0 | **HARDCORE** |
| `security/secure-sdlc/` | 17 | 34 | 17/17 | 17/17 | 49 | 0 | 0 | **HARDCORE** |
| `security/smart-contracts/` | 14 | 28 | 14/14 | 14/14 | 104 | 0 | 1 | **HARDCORE**|
| `security/va-assessment/` | 17 | 34 | 17/17 | 17/17 | 41 | 0 | 0 | **HARDCORE** |
| `systems/assembly/` | 16 | 146 | 16/16 | 16/16 | 49 | 0 | 0 | **HARDCORE** |
| `systems/binary/` | 16 | 136 | 16/16 | 16/16 | 53 | 0 | 0 | **HARDCORE** |
| `systems/compute/` | 17 | 136 | 17/17 | 17/17 | 46 | 0 | 0 | **HARDCORE** |
| `systems/containers-k8s/` | 16 | 32 | 16/16 | 16/16 | 41 | 0 | 0 | **HARDCORE** |
| `systems/docker/` | 14 | 28 | 14/14 | 14/14 | 84 | 0 | 1 | **HARDCORE**|
| `systems/embedded/` | 17 | 136 | 17/17 | 17/17 | 56 | 0 | 0 | **HARDCORE** |
| `systems/memory-management/` | 14 | 28 | 14/14 | 14/14 | 73 | 0 | 1 | **HARDCORE** |
| `systems/re-debug/` | 16 | 128 | 16/16 | 16/16 | 38 | 0 | 0 | **HARDCORE** |
| `systems/sysprog/` | 18 | 144 | 18/18 | 18/18 | 50 | 0 | 0 | **HARDCORE** |
| `systems/thread-safety/` | 14 | 28 | 14/14 | 14/14 | 69 | 0 | 1 | **HARDCORE** |
| `systems/unix-programming/` | 16 | 32 | 16/16 | 16/16 | 80 | 0 | 0 | **HARDCORE**|
| `systems/windows-sysprog/` | 14 | 28 | 14/14 | 14/14 | 84 | 0 | 1 | **HARDCORE**|

## TCP/IP depth (networking)

Extended [`networks/networking/`](./networks/networking/) with handshake/teardown/window/IP-frag/PMTU/options/slow-start (modules 19–25). TCP/IP spine = networking + ip-services + socket-programming.

## Socket programming track

Added [`networks/socket-programming/`](./networks/socket-programming/) (C, 16 modules) — Berkeley/POSIX sockets spine.

## Wave E remediation (gaps closed)

| Item | Resolution |
|------|------------|
| Missing SCA `FIDELITY` banners | Fixed on 4 sketch LESSONs |
| eBPF / io_uring | `systems/sysprog/18-*`, `19-*` |
| RDMA | `systems/compute/17-rdma-verbs-sketch` |
| GraphQL | `networks/protocols/17-graphql-over-http-sketch` |
| SPIFFE / mesh | `systems/containers-k8s/16-spiffe-*`, `networks/api-gateway/18-service-mesh-*` |
| Ledger / payments | **new** [`data/ledger-payments/`](./data/ledger-payments/) |
| Chaos / load | **new** [`engineering/chaos-load/`](./engineering/chaos-load/) |
| Classical ML / CV | **new** [`engineering/ml-cv/`](./engineering/ml-cv/) |
| Windows sysprog | **new** [`systems/windows-sysprog/`](./systems/windows-sysprog/) |

## Wave F remediation (Web2 / chain / contracts)

| Track | Focus |
|-------|--------|
| [`engineering/web2/`](./engineering/web2/) | Origin/cookies/sessions/CSRF/CORS/REST/cache/SPA/rate/headers (14 mods + csrf-gate harness) |
| [`security/blockchain/`](./security/blockchain/) | Hash-link/Merkle/PoW/PoS/UTXO/account/fees/reorg — no mainnet keys (14 mods + hash-link harness) |
| [`security/smart-contracts/`](./security/smart-contracts/) | ABI/CEI/reentrancy/ERC-20/proxy — defensive façades only (14 mods + erc20-invariant harness) |

## Wave G remediation (Docker)

| Track | Focus |
|-------|--------|
| [`systems/docker/`](./systems/docker/) | Dockerfile/cache/multi-stage/context → tag/digest → mounts/ports/Compose/registry → non-root delivery (14 mods + image-ref harness). Companion to `containers-k8s` (OCI/K8s). **No live daemon.** |

## Wave H remediation (Unix / APUE)

| Track | Focus |
|-------|--------|
| [`systems/unix-programming/`](./systems/unix-programming/) | Classic APUE spine in C: FD/open/partial I/O/lseek/stat/dirs/umask/links/dup2/fcntl/locks/env/rlimit/clocks/wait (16 mods). Companion to `sysprog` (process/IPC/reactor). |

## Wave I remediation (RPC @ SOLID)

| Track | Focus |
|-------|--------|
| [`networks/rpc/`](./networks/rpc/) | JSON-RPC + gRPC framing, correlation/deadlines, idempotent retry, overload shed, auth/window/breaker, delivery semantics (14 mods, median lab LOC ≈47, adversarial harness). Companion to `protocols/08` sketch. |

## Wave J remediation (enterprise-wire P0–P2)

| Track | Focus |
|-------|--------|
| [`networks/enterprise-wire/`](./networks/enterprise-wire/) | RADIUS/Diameter, SOCKS5, Redis RESP, VXLAN/Geneve, DoH/DoT, Syslog 5424, ACME, LDAP, SMB2, NETCONF/RESTCONF, Postgres FE/BE (16 mods, median ≈46, wire-caps harness). |


## Wave K remediation (P2P / BDD / XP / memory / threads / async)

| Track | Focus |
|-------|--------|
| [`networks/p2p/`](./networks/p2p/) | Peer/gossip/DHT/bitfield/reputation/eclipse gates |
| [`engineering/bdd/`](./engineering/bdd/) | Gherkin/steps/outlines/living docs |
| [`engineering/extreme-programming/`](./engineering/extreme-programming/) | TDD/CI/YAGNI/pair/velocity |
| [`systems/memory-management/`](./systems/memory-management/) | Arena/slab/UAF tags/OOM |
| [`systems/thread-safety/`](./systems/thread-safety/) | Deadlock/atomics/MPMC/ABA |
| [`engineering/async-parallel/`](./engineering/async-parallel/) | Futures/cancel/work-steal/pipeline |

## Residual (honest — not curriculum holes)

| Item | Status |
|------|--------|
| Most capstones still BRIEF-only | Intentional; harnesses exist on key tracks — expand as needed |
| Live Vault/Envoy/Tenable/GPU/cluster/Windows kernel | Out of scope — façades stay `FIDELITY`-labeled |

Hub: [`README.md`](./README.md)

## Wave L remediation (error handling)

| Track | Focus |
|-------|--------|
| [`engineering/error-handling/`](./engineering/error-handling/) | Panic/Result · typed codes · chains · errno/retry · envelopes · redact · breaker |

## Wave M remediation (P0 TOY → SOLID/DEEP)

Cleared all eight TOY tracks + `systems/unix-programming` THIN debt. Medians 80–117 LOC; **0** labs &lt;25 LOC on remediated set. Priority runnable harnesses added under firewall-proxy / api-gateway / sql-rdbms. See [`HARDCORE_REALWORLD_REVIEW.md`](./HARDCORE_REALWORLD_REVIEW.md).

## Wave N — HOTP/TOTP/CAPTCHA

| Track | Focus |
|-------|--------|
| [`security/otp-captcha/`](./security/otp-captcha/) | RFC 4226/6238 vectors + CAPTCHA bind/rate/PoW |

## Wave O — thin-lab clear + harness batch

Cleared remaining `lab_*.rs` &lt;25 LOC; +16 priority runnable capstones (crypto/secrets/messaging/WebRTC/IP/LLM/SDK).

## Wave P — runtime debugging

| Track | Focus |
|-------|--------|
| [`systems/runtime-debug/`](./systems/runtime-debug/) | PID attach SM · stacktraces · dumps · Valgrind/ASan |

- **`security/v2x-crypto`** (SOLID): AES-128-CCM, AES-CMAC, ECIES-1609 teaching, ECDSA P-256, BrainpoolP256r1 (OpenSSL), ECQV reconstruct, butterfly HKDF, SM2/SM3/SM4.

- **`security/api-oauth-jwt`** (SOLID): PKCE/PAR/RAR/DPoP, JWT HS256/RS256 verify, mTLS client bind, OWASP API Top-10 gates.
- **`networks/card-channels`** (SOLID): ISO 7816 ATR/APDU, T=0/T=1, SWP/SPI/UART/GPI, GlobalPlatform SELECT.
- **`systems/embedded` 17–20**: clock tree, RTC calendar, reset-cause catalog, ground/return EMC design-review sketch.
