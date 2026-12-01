# MasterCoder — track audit (66 tracks)

Review date: 2026-12-01. Companion to [`GAPS_REVIEW.md`](./GAPS_REVIEW.md) and [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md).

Paths use the topic-folder layout. The old flat `security/` track is now [`security/controls/`](./security/controls/).

## CRITICAL — crypto ECC

**Was:** applied-crypto track stopped at KMS envelope (00–15); **no production ECC**
(ECDSA / Ed25519 / X25519) despite being the usual signature + ECDH path.

**Now filled:** `security/crypto/16-ecdsa-p256`, `17-ed25519`, `18-x25519-ecdh`, `19-ecc-threat-model`
— complete labs + `#[cfg(test)]`, correct-use via `ring` only (no DIY curve math).

## Per-track status

| Track | Status |
|-------|--------|
| `languages/js/` | Strong LTHW spine (23 modules). **LTHW.md added.** Capstones BRIEF-only. |
| `languages/rust/` | Deep language + production (22). LTHW present. Capstones BRIEF-only. |
| `languages/ds/` | Full DSA Rust track (19). Many short templated LESSONs. Capstones BRIEF-only. |
| `languages/dart/` | Deep Dart track (20). **LTHW.md added.** Capstones BRIEF-only. |
| `mobile/flutter/` | Deep UI/architecture (20). LTHW present. Capstones BRIEF-only. |
| `mobile/ios/` | Native iOS platform (16). Host SPM/`swift test`. Capstones BRIEF-only. |
| `mobile/android/` | Native Android platform (16). Host `kotlinc`/`make test`. Capstones BRIEF-only. |
| `languages/c/` | Deep systems C (20). LTHW present. Some short LESSONs. Capstones BRIEF-only. |
| `languages/cpp/` | Deep modern C++ (19). LTHW present. Capstones BRIEF-only. |
| `languages/java/` | JVM → delivery (18). **LTHW.md added.** Capstones BRIEF-only. |
| `languages/kotlin/` | Null → coroutines → delivery (17). **LTHW.md added.** Capstones BRIEF-only. |
| `languages/python/` | Data model → async → ops (20). LTHW present. Capstones BRIEF-only. |
| `languages/perl/` | Full ops/scripting track (15). LTHW present. Capstones BRIEF-only. |
| `languages/shell/` | POSIX/Bash ops (14). LTHW present. Capstones BRIEF-only. |
| `languages/zig/` | Comptime → resilience (15). LTHW present. Capstones BRIEF-only. |
| `languages/swift/` | Optionals → concurrency (16). LTHW present. Capstones BRIEF-only. |
| `systems/embedded/` | Host-sim HAL track (17). Short LESSONs common. Capstones BRIEF-only. |
| `networks/wireless/` | NFC/BLE/Wi-Fi host-sim (14). Short LESSONs; several sketches. Capstones BRIEF-only. |
| `systems/binary/` | Bits → formats → parsers (16). Short LESSONs; sketch modules. Capstones BRIEF-only. |
| `systems/sysprog/` | Unix sysprog (17). Sketch-heavy reactor/IPC. Capstones BRIEF-only. |
| `security/crypto/` | **00–19 complete** (ECC CRITICAL filled). Rust/`ring`. Capstones BRIEF-only. |
| `data/data-systems/` | Messaging → HA (18). Sketch modules present. Capstones BRIEF-only. |
| `iot/iot-ot/` | Edge/OT (18). Several sketches. Capstones BRIEF-only. |
| `security/controls/` | Defensive controls (18). Some sketches. Capstones BRIEF-only. (was flat `security/`) |
| `security/secure-sdlc/` | **NEW** AppSec Secure SDLC lifecycle/gates (17 modules, Rust). Capstones BRIEF-only. Overlaps `security/controls/` as process vs controls. |
| `security/appsec-assessment/` | **NEW** Authorized assessment methodology (16 modules, Rust): RoE gate → PTES-like phases → fixture recon → OWASP/findings → CVSS/report/retest/metrics. Capstones BRIEF-only. Companion to `security/secure-sdlc/` + `security/controls/`. |
| `data/data-formats/` | Streams → ASN.1 (17+). Sketch modules. Capstones BRIEF-only. |
| `data/schema-codegen/` | **NEW** Schema → codegen (16 modules, Rust): IR pipeline → ASN.1-like AST → type map → encoding-aware IR → Rust/Java emit → Emitter trait → constraints/goldens/CLI/oracle/defensive caps/SDK layout. Capstones BRIEF-only. Companion to `data/data-formats/`. |
| `networks/networking/` | Packets → PCAP (17). Short LESSONs; sketches. Capstones BRIEF-only. |
| `systems/re-debug/` | Debug + educational RE (16). Short LESSONs; sketches. Capstones BRIEF-only. |
| `engineering/se-arch/` | ADRs → platforms (16). Some sketches. Capstones BRIEF-only. |
| `systems/compute/` | Mem/IO/CPU/GPU sims (16). Some sketches. Capstones BRIEF-only. |
| `networks/protocols/` | App-layer frames (16). Short LESSONs; sketch modules. Capstones BRIEF-only. |
| `engineering/sdk-libraries/` | **NEW** SDK & library engineering (17 modules, Rust): library mindset → API surface → SemVer detector → errors/builders → HTTP SDK → OpenAPI IR → FFI/wrappers → docs/features → contracts → SBOM/publish. Capstones BRIEF-only. Companion to `data/schema-codegen/` + `engineering/se-arch/`. |
| `systems/assembly/` | **NEW** AArch64 assembly (16 modules, C + `.S`): mindset → mov/add/cmp → AAPCS64 → frames → ldr/str → loops → bits → leaf/nonleaf → x86 mental decode → inline asm → NEON → nm → otool parse → canary awareness → ABI → lib delivery. `make test` on darwin arm64. Capstones BRIEF-only. |
| `data/compression/` | **NEW** Data compression (16 modules, Rust): mindset → RLE → Huffman → canonical → LZ77/LZSS → DEFLATE blocks (RFC 1951) → zlib (RFC 1950) → gzip (RFC 1952) → dict → CRC → streaming → sniff → goldens → bomb caps → codec API. Capstones BRIEF-only. |
| `media/ffmpeg/` | **NEW** FFmpeg / media pipeline (17 modules, C11): mindset → FourCC → NAL framing → MPEG-TS → ISO BMFF → AVCC/HVCC → ADTS → PTS/DTS → BSF → transcode → libav map → filters → hwaccel → goldens → partial → parser DoS caps → CLI/probe parity. Host `make test` **without** ffmpeg binary. Capstones BRIEF-only. |
| `security/malware-analysis/` | **NEW** Defensive malware analysis / IR (16 modules, Rust): ethics → ext vs content → magic → polyglot → PE/ELF triage → PDF/OLE heuristics → entropy/strings → YARA-like → hashes → telemetry → findings → detection map → IR handoff. **No malware / exploits / samples.** Capstones BRIEF-only. |
| `security/purple-team/` | **NEW** Authorized purple-team / adversarial simulation for defense (16 modules, Rust): RoE → kill-chain → ATT&CK catalog → red phases (no exploits) → blue detection → scenario packs → attack-path → purple loop → containment → tabletop → MTTD/MTTC → AAR. **No exploits / malware / phishing kits.** Capstones BRIEF-only. |
| `games/game-dev/` | **NEW** Game development engine core (18 modules, Rust): mindset/frame budget → fixed timestep → Vec/Mat → transforms → ECS → systems → input → AABB/SAT → Verlet → anim FSM → audio bus → asset IR (glTF) → prefabs → snapshot interp → behavior trees → perf budgets → versioned save → build configs. Host-testable **without** GPU/window. Capstones BRIEF-only. |
| `networks/firewall-proxy/` | **NEW** Firewall + proxy defensive (16 modules, Rust): mindset → 5-tuple ACL → ordered rules → stateful → NAT → zones → L7 allowlist → forward/reverse proxy → TLS policy data → WAF eval (no evasion) → appliance caps → HA → flow logs → policy-as-code → change control. Capstones BRIEF-only. |
| `networks/api-gateway/` | **NEW** API gateway edge core (18 modules, Rust): mindset → route match/priority → LB → health → JWT/RBAC → token bucket → transforms → retries → circuit breaker → CORS → versioning → access log → plugin order → hot-reload → canary. Capstones BRIEF-only. |
| `networks/ip-services/` | **NEW** Classic IP services protocols (16 modules, Rust): ICMP/DNS/DNSSEC/DHCP/DHCPv6/NTP/BGP/SNMP/LLDP/OSPF sketches + bomb caps + goldens. Capstones BRIEF-only. |
| `networks/messaging/` | **NEW** Messaging / SMSC (16 modules, Rust): SMPP PDUs → SMSC route → GSM 03.40 TPDU → AMQP/MQTT/XMPP → signed webhooks → dedup/throttle. **No spam/SS7 exploits.** Capstones BRIEF-only. |
| `security/secrets-hsm/` | **NEW** Vault/secret store/HSM/SE (16 modules, Rust): KV/lease → dynamic creds → policy → transit → PKCS#11 → SE APDU → attestation → rotation → break-glass → zeroize. Capstones BRIEF-only. |
| `security/va-assessment/` | **NEW** Authorized VA (17 modules, Rust): RoE → asset CMDB → discovery/policy → auth scan gate → plugin/finding/CVSS → Tenable.sc/VM-style repo/export vocabulary → FP → remediation → continuous VA. **No exploits.** Capstones BRIEF-only. |
| `security/pki-v2x/` | **NEW** PKI + V2X PKI (17 modules, Rust): X.509/SAN/EKU → chain → CRL/OCSP → CT → IEEE 1609.2 / ETSI ITS → PSE batch → SCMS roles → trust-store pin. **No forgery/compromise kits.** Capstones BRIEF-only. |
| `networks/messaging-ext/` | **NEW** Other messaging protocols (17 modules, Rust): SMTP/IMAP/MIME → STOMP/NATS/Kafka → RCS/MM4 → FIX → Matrix/AP → IRC → WebPush → JMS map. Companion to `messaging/`. Capstones BRIEF-only. |
| `security/iam-identity/` | **NEW** IAM / identity (18 modules, Rust): principals → RBAC/ABAC → OAuth/OIDC/JWT → API tokens → FIDO/WebAuthn → MFA → KYC → BYOD → federation → SCIM → access review. **No bypass/fraud kits.** Capstones BRIEF-only. |
| `engineering/llm-ai/` | **NEW** LLM / AI engineering (18 modules, Rust): tokens/context → prompts → structured output → tools → RAG → agents → eval → safety filters → cost/latency → tracing → routing → prompt versioning. Capstones BRIEF-only. |
| `security/digital-forensics/` | **NEW** Authorized digital forensics (18 modules, Rust): ethics/RoE → custody → hash → image/MBR-GPT → FAT/NTFS/ext → timeline → carve → memory → PCAP → browser/logs → report/seal. **No malware samples / unauthorized acquisition.** Capstones BRIEF-only (+ `custody-ledger` harness). |
| `data/sql-rdbms/` | **NEW** SQL/RDBMS (16 modules, Rust): algebra → joins → isolation/MVCC → WAL → online DDL → PITR. ASCII diagrams on all LESSONs. |
| `systems/containers-k8s/` | **NEW** Containers/K8s (16 modules, Rust): OCI → Pod/probes → Service/Ingress → NetPol → HPA/RBAC → rollout. Host-testable without cluster. |
| `engineering/cicd-supply-chain/` | **NEW** CI/CD supply chain (16 modules, Rust): pipeline IR → SBOM/SLSA → Sigstore → admission → canary → provenance consumer. |
| `networks/webrtc/` | **NEW** WebRTC (16 modules, Rust): SDP/ICE → RTP/RTCP → jitter/NACK → SFU → BWE → call QoS. |
| `security/ip-ai-protection/` | **NEW** IP in Age of AI (17 modules, Rust): provenance → SPDX → origin/output → watermark → RAG ACL → trade-secret egress → DMCA workflow → weight ACL → release gate. **No piracy/DRM-circumvent/model-steal kits.** |
| `data/fast-query-parsers/` | **NEW** Fast lossless parsers (17 modules, Rust): zero-copy spans → lexer → CSV/SQL/JQL → streaming → fuzz roundtrip → bomb caps → bench gate. |
| `networks/dpi-pipeline/` | **NEW** Authorized DPI (17 modules, Rust): ethics → lossless capture → L3–L7 parse → rewrite/checksum → TLS policy + lab-key decrypt → AEAD egress → drop metrics. **No unauthorized sniff/MITM kits.** |
| `engineering/unified-logging/` | **NEW** Unified format logging (17 modules, Rust): core fields → JSON lines → ECS/OTel → correlation → redact → sample → multi-sink → schema version → audit split → conformance. |
| `engineering/health-monitoring/` | **NEW** Health & monitoring (17 modules, Rust): liveness/readiness/startup → deps → metrics IR → Prom text → SLI/SLO/burn → alerts → cardinality/staleness → conformance. |
| `networks/socket-programming/` | **NEW** Berkeley/POSIX socket programming (16 modules, C): API map → sockaddr → listen/accept/connect → partial I/O → nonblock/select/poll → options → UDP/Unix → shutdown → getaddrinfo → accept caps.
| `security/sca-oss-risk/` | **NEW** Black Duck–class SCA/OSS risk product core (17 modules, Rust): lockfile inventory → PURL → license policy → CVE range match → snippet KB sketch → CycloneDX → CI gate → container/AI/ASPM → release report. **No exploits / license piracy.** |
| `engineering/web2/` | **NEW** Web2 platform (14 modules, Rust): origin/SameSite → cookies/sessions → CSRF/CORS → REST/cache/ETag → SPA auth → rate/upload/headers → delivery. |
| `security/blockchain/` | **NEW** Blockchain fundamentals (14 modules, Rust): hash-link/Merkle → PoW/PoS sketches → UTXO/account → sig gate → fees/reorg/light client/bridge caps. **No mainnet keys.** |
| `security/smart-contracts/` | **NEW** Smart contracts / EVM façades (14 modules, Rust): ABI/calldata/storage → msg.sender → CEI/reentrancy → ERC-20 invariants → proxy admin. **Defensive only — no exploit kits.** |
| `systems/docker/` | **NEW** Docker engine (14 modules, Rust): Dockerfile IR → layer cache/multi-stage → context/dockerignore → tag/digest → create/mounts/ports → Compose deps → registry scope → non-root delivery. **No live daemon / escape kits.** |
| `systems/unix-programming/` | **NEW** Unix programming / APUE classic (16 modules, C): FD/open → partial I/O/lseek → stat/dirs/umask/links → dup2/fcntl/locks → env/getopt → rlimit/clocks/wait → delivery. Companion to `sysprog`. |
| `networks/rpc/` | **NEW** RPC systems (14 modules, Rust, SOLID depth): JSON-RPC envelopes → correlation/deadlines → idempotent retry → overload shed → gRPC length-preface → status/auth/window → route/breaker/semantics → delivery. Companion to `protocols` gRPC sketch. |
| `networks/p2p/` | **NEW** P2P (14 modules, Rust, SOLID): peer ID/handshake → gossip/DHT → discovery/NAT policy → bitfield/rarest-first → reputation/framing → eclipse/sybil/churn → delivery. |
| `engineering/bdd/` | **NEW** BDD (14 modules, Rust, SOLID): Gherkin → steps/outlines/hooks → living docs/flaky → tables/background/JSON → ambiguous steps → delivery. |
| `engineering/extreme-programming/` | **NEW** XP (14 modules, Rust, SOLID): TDD RGR → characterization/YAGNI → CI/pair/release/spike → refactor/ownership/lint → acceptance/velocity → delivery. |
| `systems/memory-management/` | **NEW** Memory management (14 modules, Rust, SOLID): arena/freelist/slab → align → UAF/double-free tags → leak/NUMA/OOM → delivery. |
| `systems/thread-safety/` | **NEW** Thread safety (14 modules, Rust, SOLID): deadlock wait-for → RwLock/atomics → MPMC/barrier → Treiber ABA → delivery. |
| `engineering/async-parallel/` | **NEW** Async & parallel (14 modules, Rust, SOLID): poll/cancel/select → nursery/backpressure → work-steal/pipeline → shutdown drain → delivery. |
| `systems/runtime-debug/` | **NEW** Runtime debug (14 modules, Rust, SOLID): attach SM → unwind → core/minidump → Valgrind/ASan → redact.
| `security/otp-captcha/` | **NEW** HOTP/TOTP/CAPTCHA (14 modules, Rust, SOLID): SHA1/HMAC → RFC 4226/6238 → replay/skew → CAPTCHA bind/PoW/lockout.
| `engineering/error-handling/` | **NEW** Error handling (14 modules, Rust, SOLID): panic/Result → taxonomy/chains → errno/retry → envelopes/redact → breaker/delivery. |
| `networks/enterprise-wire/` | **NEW** Enterprise wire P0–P2 (16 modules, Rust, SOLID): RADIUS/Diameter → SOCKS5/RESP → VXLAN/Geneve → DoH/DoT/Syslog/ACME → LDAP/SMB2/NETCONF/RESTCONF/Postgres FE/BE → delivery. |

## Standards / RFC coverage (2026-12-01)

- **79/79** tracks have `REFERENCES.md` (module → RFC/ISO/NIST/OASIS/spec).
- Hub index: [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md). Each track `LESSON.md` includes a `## Standards` PRIMARY cite **and** ASCII `## Diagram` (` ```text `, no mermaid) — see [`TOPIC_GAPS_REVIEW.md`](./TOPIC_GAPS_REVIEW.md).

## Remaining next-wave gaps

1. **Capstones mostly BRIEF-only** — runnable harnesses exist on select tracks; most BRIEFs still placeholder.
2. **Sketches** — **FIDELITY**-labeled; still not live Vault/Envoy/Tenable/GPU/cluster/Windows kernel.
3. **P0 depth debt:** Cleared in Wave M — see [`HARDCORE_REALWORLD_REVIEW.md`](./HARDCORE_REALWORLD_REVIEW.md). Remaining: BRIEF-only capstones (P1).
4. **Wave I (2026-12-01):** RPC systems track at SOLID lab depth.
5. **Wave J (2026-12-01):** Enterprise wire P0–P2 protocols.
6. **Wave K (2026-12-01):** P2P + BDD + XP + memory + thread-safety + async/parallel — **79** tracks.
7. **Wave L (2026-12-01):** Error handling & exceptions — **82** tracks.
8. **Wave M (2026-12-01):** P0 TOY deepen (web2/chain/contracts/ml-cv/windows/chaos/ledger/docker) + unix FD I/O + priority harnesses.
9. **Wave N (2026-12-01):** HOTP/TOTP/CAPTCHA — **82** tracks.
10. **Wave O (2026-12-01):** Residual thin-lab clear + priority BRIEF harnesses (crypto/secrets/messaging/webrtc/ip/llm/sdk).
11. **Wave P (2026-12-01):** Runtime debugging (attach/Valgrind/dumps) — **82** tracks.

## Verify

```bash
cd mastercoder/security/crypto && cargo test --workspace --lib
cd mastercoder/security/secure-sdlc && cargo test --workspace --lib
cd mastercoder/security/appsec-assessment && cargo test --workspace --lib
cd mastercoder/data/schema-codegen && cargo test --workspace --lib
cd mastercoder/engineering/sdk-libraries && cargo test --workspace --lib
cd mastercoder/systems/assembly && make test
cd mastercoder/data/compression && cargo test --workspace --lib
cd mastercoder/media/ffmpeg && make test
cd mastercoder/security/malware-analysis && cargo test --workspace --lib
cd mastercoder/security/purple-team && cargo test --workspace --lib
cd mastercoder/games/game-dev && cargo test --workspace --lib
cd mastercoder/networks/firewall-proxy && cargo test --workspace --lib
cd mastercoder/networks/api-gateway && cargo test --workspace --lib
cd mastercoder/networks/ip-services && cargo test --workspace --lib
cd mastercoder/networks/messaging && cargo test --workspace --lib
cd mastercoder/security/secrets-hsm && cargo test --workspace --lib
cd mastercoder/security/va-assessment && cargo test --workspace --lib
cd mastercoder/security/pki-v2x && cargo test --workspace --lib
cd mastercoder/networks/messaging-ext && cargo test --workspace --lib
cd mastercoder/security/iam-identity && cargo test --workspace --lib
cd mastercoder/engineering/llm-ai && cargo test --workspace --lib
cd mastercoder/security/digital-forensics && cargo test --workspace --lib
cd mastercoder/data/sql-rdbms && cargo test --workspace --lib
cd mastercoder/systems/containers-k8s && cargo test --workspace --lib
cd mastercoder/engineering/cicd-supply-chain && cargo test --workspace --lib
cd mastercoder/networks/webrtc && cargo test --workspace --lib
cd mastercoder/security/ip-ai-protection && cargo test --workspace --lib
cd mastercoder/data/fast-query-parsers && cargo test --workspace --lib
cd mastercoder/networks/dpi-pipeline && cargo test --workspace --lib
cd mastercoder/engineering/unified-logging && cargo test --workspace --lib
cd mastercoder/engineering/health-monitoring && cargo test --workspace --lib
cd mastercoder/security/sca-oss-risk && cargo test --workspace --lib
cd mastercoder/mobile/ios && make test
cd mastercoder/mobile/android && make test
cd mastercoder/security/controls && cargo test --workspace --lib
```
