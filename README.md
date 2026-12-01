# MasterCoder

Multi-language **hardcore programmer** tracks — language mastery, algorithms, frameworks, production patterns, security, and delivery.

Tracks are grouped by **topic folder** so related curricula sit together (languages, mobile, systems, networks, data, media, games, security, engineering, IoT). Each leaf folder is still a self-contained track with its own `START_HERE.md`.

**Policy:** Language-specific tracks use that language. **Domain** tracks (architecture, security, networking, protocols, etc.) use **Rust, C, or C++** only — not Python.

## Groups → tracks

| Group | Tracks (new paths) |
|-------|--------------------|
| [`languages/`](./languages/) | [`js`](./languages/js/), [`rust`](./languages/rust/), [`c`](./languages/c/), [`cpp`](./languages/cpp/), [`java`](./languages/java/), [`kotlin`](./languages/kotlin/), [`python`](./languages/python/), [`perl`](./languages/perl/), [`shell`](./languages/shell/), [`zig`](./languages/zig/), [`swift`](./languages/swift/), [`dart`](./languages/dart/), [`ds`](./languages/ds/) |
| [`mobile/`](./mobile/) | [`flutter`](./mobile/flutter/), [`ios`](./mobile/ios/), [`android`](./mobile/android/) |
| [`systems/`](./systems/) | [`embedded`](./systems/embedded/), [`sysprog`](./systems/sysprog/), [`unix-programming`](./systems/unix-programming/), [`assembly`](./systems/assembly/), [`binary`](./systems/binary/), [`compute`](./systems/compute/), [`re-debug`](./systems/re-debug/), [`containers-k8s`](./systems/containers-k8s/), [`docker`](./systems/docker/), [`windows-sysprog`](./systems/windows-sysprog/), [`memory-management`](./systems/memory-management/), [`thread-safety`](./systems/thread-safety/), [`runtime-debug`](./systems/runtime-debug/) |
| [`networks/`](./networks/) | [`networking`](./networks/networking/), [`protocols`](./networks/protocols/), [`ip-services`](./networks/ip-services/), [`messaging`](./networks/messaging/), [`messaging-ext`](./networks/messaging-ext/), [`wireless`](./networks/wireless/), [`firewall-proxy`](./networks/firewall-proxy/), [`api-gateway`](./networks/api-gateway/), [`webrtc`](./networks/webrtc/), [`dpi-pipeline`](./networks/dpi-pipeline/), [`socket-programming`](./networks/socket-programming/), [`rpc`](./networks/rpc/), [`enterprise-wire`](./networks/enterprise-wire/), [`p2p`](./networks/p2p/), [`card-channels`](./networks/card-channels/) |
| [`data/`](./data/) | [`data-formats`](./data/data-formats/), [`data-systems`](./data/data-systems/), [`compression`](./data/compression/), [`schema-codegen`](./data/schema-codegen/), [`sql-rdbms`](./data/sql-rdbms/), [`fast-query-parsers`](./data/fast-query-parsers/), [`ledger-payments`](./data/ledger-payments/) |
| [`media/`](./media/) | [`ffmpeg`](./media/ffmpeg/) |
| [`games/`](./games/) | [`game-dev`](./games/game-dev/) |
| [`security/`](./security/) | [`controls`](./security/controls/) *(ex-`security/`)*, [`secure-sdlc`](./security/secure-sdlc/), [`appsec-assessment`](./security/appsec-assessment/), [`va-assessment`](./security/va-assessment/), [`crypto`](./security/crypto/), [`secrets-hsm`](./security/secrets-hsm/), [`pki-v2x`](./security/pki-v2x/), [`iam-identity`](./security/iam-identity/), [`ip-ai-protection`](./security/ip-ai-protection/), [`sca-oss-risk`](./security/sca-oss-risk/), [`digital-forensics`](./security/digital-forensics/), [`malware-analysis`](./security/malware-analysis/), [`purple-team`](./security/purple-team/), [`blockchain`](./security/blockchain/), [`smart-contracts`](./security/smart-contracts/), [`otp-captcha`](./security/otp-captcha/), [`v2x-crypto`](./security/v2x-crypto/), [`api-oauth-jwt`](./security/api-oauth-jwt/) |
| [`engineering/`](./engineering/) | [`se-arch`](./engineering/se-arch/), [`sdk-libraries`](./engineering/sdk-libraries/), [`llm-ai`](./engineering/llm-ai/), [`cicd-supply-chain`](./engineering/cicd-supply-chain/), [`unified-logging`](./engineering/unified-logging/), [`health-monitoring`](./engineering/health-monitoring/), [`chaos-load`](./engineering/chaos-load/), [`ml-cv`](./engineering/ml-cv/), [`web2`](./engineering/web2/), [`bdd`](./engineering/bdd/), [`extreme-programming`](./engineering/extreme-programming/), [`async-parallel`](./engineering/async-parallel/), [`error-handling`](./engineering/error-handling/) |
| [`iot/`](./iot/) | [`iot-ot`](./iot/iot-ot/) |

### Track focus (at a glance)

| Track | Path | Impl | Focus |
|-------|------|------|--------|
| JavaScript / TypeScript / React | [`languages/js/`](./languages/js/) | JS/TS | Language + React + production |
| Rust | [`languages/rust/`](./languages/rust/) | Rust | Ownership → async → crates |
| Data structures & algorithms | [`languages/ds/`](./languages/ds/) | Rust | Complexity → graphs → DP |
| Dart | [`languages/dart/`](./languages/dart/) | Dart | Null safety → isolates → packages |
| Flutter | [`mobile/flutter/`](./mobile/flutter/) | Dart | Widgets → architecture → plugins |
| iOS (native platform) | [`mobile/ios/`](./mobile/ios/) | Swift | Lifecycle → nav → net → push → App Store |
| Android (native platform) | [`mobile/android/`](./mobile/android/) | Kotlin | Lifecycle → Compose state → Play delivery |
| C | [`languages/c/`](./languages/c/) | C | Pointers → UB → libraries |
| C++ | [`languages/cpp/`](./languages/cpp/) | C++ | RAII → templates → STL |
| Java | [`languages/java/`](./languages/java/) | Java | JVM → concurrency → delivery |
| Kotlin | [`languages/kotlin/`](./languages/kotlin/) | Kotlin | Null safety → coroutines → Gradle |
| Python | [`languages/python/`](./languages/python/) | Python | Data model → async → packaging |
| Perl | [`languages/perl/`](./languages/perl/) | Perl | Context → regex → CPAN → taint |
| Shell (Bash/POSIX) | [`languages/shell/`](./languages/shell/) | Bash | Quoting → pipelines → ops → safe find |
| Zig | [`languages/zig/`](./languages/zig/) | Zig | Comptime → allocators → build |
| Swift | [`languages/swift/`](./languages/swift/) | Swift | Optionals → concurrency → SPM |
| Embedded | [`systems/embedded/`](./systems/embedded/) | C | MMIO → IRQ → OTA → clock/RTC/reset/ground → host-sim HAL |
| Wireless (NFC/BLE/Wi-Fi) | [`networks/wireless/`](./networks/wireless/) | C | RF → NFC/SE → BLE → 802.11 → coex |
| Binary | [`systems/binary/`](./systems/binary/) | C | Bitwise → ELF/PE/Mach-O → parsers |
| Unix system programming | [`systems/sysprog/`](./systems/sysprog/) | C | fork → IPC → portable reactor |
| Unix programming (APUE) | [`systems/unix-programming/`](./systems/unix-programming/) | C | FD/open/I/O → stat/dirs/umask → dup2/fcntl/locks → rlimit/wait |
| Applied cryptography | [`security/crypto/`](./security/crypto/) | Rust | Correct-use: KDF → AEAD → ECC (`ring`) → PQC migration → keys → KMS |
| Data systems | [`data/data-systems/`](./data/data-systems/) | Rust | Messaging → cache → vectors → HA → Raft sketch |
| IoT + OT | [`iot/iot-ot/`](./iot/iot-ot/) | Rust | MQTT/edge → PLC/Modbus → safety → fleet |
| Security (defensive controls) | [`security/controls/`](./security/controls/) | Rust | Threat model → SDL → auth → privacy → IR |
| Secure SDLC (AppSec lifecycle) | [`security/secure-sdlc/`](./security/secure-sdlc/) | Rust | Requirements → gates → CI → attestation → vuln SLA |
| AppSec assessment (authorized) | [`security/appsec-assessment/`](./security/appsec-assessment/) | Rust | RoE → PTES phases → OWASP map → report → retest |
| Data formats | [`data/data-formats/`](./data/data-formats/) | Rust | Streams → JSON → protobuf → ASN.1 → CBOR/Avro |
| Schema codegen | [`data/schema-codegen/`](./data/schema-codegen/) | Rust | ASN.1/schemas → IR → Rust/Java emit |
| Networking / TCP/IP | [`networks/networking/`](./networks/networking/) | C | Eth/IP/TCP → routing → congestion → handshake/window/PMTU → PCAP |
| RE & debug | [`systems/re-debug/`](./systems/re-debug/) | C | Debugger model → toy RE → safe scope |
| SE / Architecture | [`engineering/se-arch/`](./engineering/se-arch/) | Rust | ADRs → hexagonal/DDD → SRE → platforms |
| Compute (mem/IO/CPU/GPU) | [`systems/compute/`](./systems/compute/) | C | Latency → caches → SIMD → GPU host sims |
| Protocols (app-layer) | [`networks/protocols/`](./networks/protocols/) | C | HTTP/WS/MQTT/SIP/SSH/QUIC → golden frames |
| SDK / Libraries | [`engineering/sdk-libraries/`](./engineering/sdk-libraries/) | Rust | API surface → SemVer → HTTP SDK → FFI → publish |
| Assembly (AArch64) | [`systems/assembly/`](./systems/assembly/) | C + `.S` | Registers → AAPCS64 → NEON → ABI delivery (darwin arm64) |
| Compression | [`data/compression/`](./data/compression/) | Rust | RLE → Huffman → LZ → DEFLATE/zlib/gzip (RFC 1950–1952) |
| FFmpeg / media pipeline | [`media/ffmpeg/`](./media/ffmpeg/) | C | Containers → NAL/BMFF → PTS/DTS → filters → parser caps |
| Malware analysis (defensive) | [`security/malware-analysis/`](./security/malware-analysis/) | Rust | Safe handling → magic/PE/ELF triage → YARA-like → IR handoff |
| Purple team (authorized) | [`security/purple-team/`](./security/purple-team/) | Rust | RoE → kill-chain/ATT&CK → scenarios → purple loop → AAR |
| Game development (engine core) | [`games/game-dev/`](./games/game-dev/) | Rust | Loop → ECS → math/physics → netcode → AI → save/delivery |
| Firewall + proxy (defensive) | [`networks/firewall-proxy/`](./networks/firewall-proxy/) | Rust | ACL → stateful/NAT/zones → L7/WAF → proxy → appliance → change control |
| API gateway (edge core) | [`networks/api-gateway/`](./networks/api-gateway/) | Rust | Route → LB → JWT/RBAC → rate limit → breaker → canary |
| IP services protocols | [`networks/ip-services/`](./networks/ip-services/) | Rust | ICMP/DNS/DHCP/NTP/BGP/SNMP goldens (+ DNSSEC/LLDP/OSPF sketches) |
| Messaging / SMSC | [`networks/messaging/`](./networks/messaging/) | Rust | SMPP → SMSC route → GSM TPDU → AMQP/MQTT/XMPP → webhooks |
| Secrets / HSM / SE | [`security/secrets-hsm/`](./security/secrets-hsm/) | Rust | KV/lease → transit → PKCS#11 → SE APDU → rotation/zeroize |
| VA assessment (authorized) | [`security/va-assessment/`](./security/va-assessment/) | Rust | RoE → assets → scan IR → CVSS/SLA → FP → continuous VA |
| PKI + V2X PKI | [`security/pki-v2x/`](./security/pki-v2x/) | Rust | X.509/CRL/OCSP/CT → IEEE 1609.2 / ETSI ITS → SCMS → trust-store |
| Messaging protocols (ext) | [`networks/messaging-ext/`](./networks/messaging-ext/) | Rust | SMTP/IMAP/MIME → STOMP/NATS/Kafka → FIX/Matrix/IRC/push |
| IAM / identity | [`security/iam-identity/`](./security/iam-identity/) | Rust | OAuth/OIDC/JWT → FIDO → MFA → KYC → BYOD → SAML → Kerberos/LDAP → SCIM |
| LLM / AI engineering | [`engineering/llm-ai/`](./engineering/llm-ai/) | Rust | Prompts → tools → RAG → eval → safety → budgets → tracing |
| Digital forensics (authorized) | [`security/digital-forensics/`](./security/digital-forensics/) | Rust | Custody → hash/image → FS/timeline → memory/PCAP → report/seal |
| SQL / RDBMS | [`data/sql-rdbms/`](./data/sql-rdbms/) | Rust | Algebra → joins → isolation/MVCC → WAL → online DDL → PITR |
| Containers / Kubernetes | [`systems/containers-k8s/`](./systems/containers-k8s/) | Rust | OCI → Pod/probes → Service/Ingress → NetPol → HPA/RBAC → rollout |
| CI/CD supply chain | [`engineering/cicd-supply-chain/`](./engineering/cicd-supply-chain/) | Rust | Pipeline IR → SBOM/SLSA → admission → canary → provenance consumer |
| WebRTC | [`networks/webrtc/`](./networks/webrtc/) | Rust | SDP/ICE → RTP/RTCP → jitter/NACK → SFU → BWE → call QoS |
| IP protection (Age of AI) | [`security/ip-ai-protection/`](./security/ip-ai-protection/) | Rust | Provenance → SPDX → origin/output gates → RAG ACL → release |
| Fast lossless query parsers | [`data/fast-query-parsers/`](./data/fast-query-parsers/) | Rust | Spans → CSV/SQL/JQL → streaming → bomb caps → bench gate |
| DPI pipeline (authorized) | [`networks/dpi-pipeline/`](./networks/dpi-pipeline/) | Rust | Lossless parse → classify/rewrite → TLS/AEAD policy |
| Socket programming (Berkeley) | [`networks/socket-programming/`](./networks/socket-programming/) | C | socket/bind/listen/accept → partial I/O → poll → shutdown |
| Unified format logging | [`engineering/unified-logging/`](./engineering/unified-logging/) | Rust | JSON/ECS/OTel logs → correlate → redact → route → gates |
| Health & monitoring | [`engineering/health-monitoring/`](./engineering/health-monitoring/) | Rust | Probes → deps → Prom IR → SLI/SLO/burn → alerts |
| SCA / OSS risk (Black Duck–class) | [`security/sca-oss-risk/`](./security/sca-oss-risk/) | Rust | Inventory → PURL → license/CVE → SBOM → CI gate → ASPM rollup |
| Ledger & payments | [`data/ledger-payments/`](./data/ledger-payments/) | Rust | Double-entry → intents → settlement/recon (no PAN) |
| Chaos & load | [`engineering/chaos-load/`](./engineering/chaos-load/) | Rust | Load profiles → fault inject → bulkhead/retry → soak gates |
| Classical ML & CV | [`engineering/ml-cv/`](./engineering/ml-cv/) | Rust | Metrics → linear/k-means → image/NMS → model card |
| Windows sysprog (façades) | [`systems/windows-sysprog/`](./systems/windows-sysprog/) | Rust | HANDLE/path/ACL/job/PE host sketches |
| Web2 platform | [`engineering/web2/`](./engineering/web2/) | Rust | Origin/cookies/sessions → CSRF/CORS → REST/cache → SPA auth → headers |
| Blockchain fundamentals | [`security/blockchain/`](./security/blockchain/) | Rust | Hash-link/Merkle → PoW/PoS → UTXO/account → fees/reorg — no mainnet keys |
| Smart contracts (EVM façades) | [`security/smart-contracts/`](./security/smart-contracts/) | Rust | ABI/storage → CEI/reentrancy → ERC-20 invariants → proxy admin — defensive |
| Docker engine | [`systems/docker/`](./systems/docker/) | Rust | Dockerfile/cache/multi-stage → tag/digest → mounts/ports/Compose → non-root gates |
| RPC systems | [`networks/rpc/`](./networks/rpc/) | Rust | JSON-RPC/gRPC frame → correlation/deadlines → retry/shed → auth/window/breaker |
| Enterprise wire (P0–P2) | [`networks/enterprise-wire/`](./networks/enterprise-wire/) | Rust | RADIUS/Diameter → SOCKS5/RESP → VXLAN/Geneve → DoH/DoT/Syslog/ACME → LDAP/SMB2/NETCONF/Postgres |
| P2P systems | [`networks/p2p/`](./networks/p2p/) | Rust | Peer ID/handshake → gossip/DHT → discovery/NAT → bitfield/rarest-first → reputation/eclipse |
| BDD | [`engineering/bdd/`](./engineering/bdd/) | Rust | Gherkin parse → steps/hooks → examples → tags → living docs → delivery gate |
| Extreme programming | [`engineering/extreme-programming/`](./engineering/extreme-programming/) | Rust | TDD red/green → YAGNI/simple design → CI feedback → pairing/collective → spike/delivery |
| Memory management | [`systems/memory-management/`](./systems/memory-management/) | Rust | Arena/slab → bump/free-list → UAF tags → OOM/leak gates → ownership sketches |
| Thread safety | [`systems/thread-safety/`](./systems/thread-safety/) | Rust | Mutex/ordering → deadlock → atomics/MPMC → cancel/barrier → ABA/Treiber → gate |
| Async & parallel | [`engineering/async-parallel/`](./engineering/async-parallel/) | Rust | Futures/poll → cancel/timeout → work-steal → pipeline/backpressure → delivery |
| Error handling & exceptions | [`engineering/error-handling/`](./engineering/error-handling/) | Rust | Panic vs Result → typed codes/chains → errno/retry → envelopes/redact → breaker/gate |
| HOTP / TOTP / CAPTCHA | [`security/otp-captcha/`](./security/otp-captcha/) | Rust | HMAC-SHA1 → HOTP/TOTP RFC vectors → replay/skew → CAPTCHA bind/PoW/lockout |
| V2X crypto suite | [`security/v2x-crypto/`](./security/v2x-crypto/) | Rust | AES-CCM/CMAC → ECIES → ECDSA P-256/Brainpool → ECQV/butterfly → SM2/SM3/SM4 |
| Runtime debugging | [`systems/runtime-debug/`](./systems/runtime-debug/) | Rust | ptrace attach SM → unwind/symbolicate → core/minidump → Valgrind/ASan → dump redact |
| API OAuth / JWT hardening | [`security/api-oauth-jwt/`](./security/api-oauth-jwt/) | Rust | PKCE/PAR/RAR/DPoP → JWT HS256/RS256 → mTLS bind → OWASP API gates |
| Card data channels | [`networks/card-channels/`](./networks/card-channels/) | Rust | ISO 7816 ATR/APDU → T=0/T=1 → SWP/SPI/UART/GPI → GlobalPlatform SELECT |

## Quick start

```bash
# Language tracks
cd languages/js && npm test
cd languages/rust && cargo test --workspace
cd languages/ds && cargo test --workspace
cd languages/c && make test
cd languages/cpp && make test
cd languages/java && ./scripts/run-lab.sh 00-01
cd languages/kotlin && ./scripts/run-lab.sh 00-01
cd languages/python && python3 -m pytest
cd languages/perl && make test
cd languages/shell && make test    # Bash 4+ (brew install bash on macOS)
cd languages/zig && zig test 00-basics-comptime/lab_00_01_*.zig
cd languages/swift && swift test
cd languages/dart && dart test

# Mobile
cd mobile/flutter && flutter test
cd mobile/ios && make test          # SPM; no device
cd mobile/android && make test      # kotlinc; no emulator

# Domain tracks (Rust / C) — new topic paths
cd systems/embedded && make test
cd networks/wireless && make test
cd systems/binary && make test
cd systems/sysprog && make test
cd security/crypto && cargo test --workspace --lib
cd data/data-systems && cargo test --workspace --lib
cd iot/iot-ot && cargo test --workspace --lib
cd networks/networking && make test
cd systems/re-debug && make test
cd engineering/se-arch && cargo test --workspace --lib
cd systems/compute && make test
cd networks/protocols && make test
cd security/controls && cargo test --workspace --lib
cd security/secure-sdlc && cargo test --workspace --lib
cd security/appsec-assessment && cargo test --workspace --lib
cd data/data-formats && cargo test --workspace --lib
cd data/schema-codegen && cargo test --workspace --lib
cd engineering/sdk-libraries && cargo test --workspace --lib
cd systems/assembly && make test                 # darwin arm64; C harness + .S
cd data/compression && cargo test --workspace --lib
cd media/ffmpeg && make test
cd security/malware-analysis && cargo test --workspace --lib
cd security/purple-team && cargo test --workspace --lib
cd games/game-dev && cargo test --workspace --lib
cd networks/firewall-proxy && cargo test --workspace --lib
cd networks/api-gateway && cargo test --workspace --lib
cd networks/ip-services && cargo test --workspace --lib
cd networks/messaging && cargo test --workspace --lib
cd security/secrets-hsm && cargo test --workspace --lib
cd security/va-assessment && cargo test --workspace --lib
cd security/pki-v2x && cargo test --workspace --lib
cd networks/messaging-ext && cargo test --workspace --lib
cd security/iam-identity && cargo test --workspace --lib
cd engineering/llm-ai && cargo test --workspace --lib
cd security/digital-forensics && cargo test --workspace --lib
cd data/sql-rdbms && cargo test --workspace --lib
cd systems/containers-k8s && cargo test --workspace --lib
cd engineering/cicd-supply-chain && cargo test --workspace --lib
cd networks/webrtc && cargo test --workspace --lib
cd security/ip-ai-protection && cargo test --workspace --lib
cd data/fast-query-parsers && cargo test --workspace --lib
cd networks/dpi-pipeline && cargo test --workspace --lib
cd networks/socket-programming && make test
cd engineering/unified-logging && cargo test --workspace --lib
cd engineering/health-monitoring && cargo test --workspace --lib
cd security/sca-oss-risk && cargo test --workspace --lib
cd data/ledger-payments && cargo test --workspace --lib
cd engineering/chaos-load && cargo test --workspace --lib
cd engineering/ml-cv && cargo test --workspace --lib
cd systems/windows-sysprog && cargo test --workspace --lib
cd engineering/web2 && cargo test --workspace --lib
cd security/blockchain && cargo test --workspace --lib
cd security/smart-contracts && cargo test --workspace --lib
cd systems/docker && cargo test --workspace --lib
cd systems/unix-programming && make test
cd networks/rpc && cargo test --workspace --lib
cd networks/enterprise-wire && cargo test --workspace --lib
cd networks/p2p && cargo test --workspace --lib
cd engineering/bdd && cargo test --workspace --lib
cd engineering/extreme-programming && cargo test --workspace --lib
cd systems/memory-management && cargo test --workspace --lib
cd systems/thread-safety && cargo test --workspace --lib
cd engineering/async-parallel && cargo test --workspace --lib
cd engineering/error-handling && cargo test --workspace --lib
cd security/otp-captcha && cargo test --workspace --lib
cd security/v2x-crypto && cargo test --workspace --lib
cd systems/runtime-debug && cargo test --workspace --lib
cd security/api-oauth-jwt && cargo test --workspace --lib
cd networks/card-channels && cargo test --workspace --lib
```

Each track folder is self-contained — see its `START_HERE.md`.

## Hub docs

| Doc | Purpose |
|-----|---------|
| [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md) | Standards & RFCs across all tracks |
| [`TRACK_AUDIT.md`](./TRACK_AUDIT.md) | Per-track status audit |
| [`PRODUCTION_REVIEW.md`](./PRODUCTION_REVIEW.md) | Production coverage & gaps by topic group |
| [`GAPS_REVIEW.md`](./GAPS_REVIEW.md) | Hard-way / production gap history |
| [`TOPIC_GAPS_REVIEW.md`](./TOPIC_GAPS_REVIEW.md) | Full topic review: depth, diagrams, missing domains |
| [`HARDCORE_COVERAGE_REVIEW.md`](./HARDCORE_COVERAGE_REVIEW.md) | End-to-end hardcore bar scorecard (all tracks) |
| [`HARDCORE_REALWORLD_REVIEW.md`](./HARDCORE_REALWORLD_REVIEW.md) | Advanced / real-world problem-solving depth audit |

Standards & RFCs: every track has `REFERENCES.md`; every `LESSON.md` cites a PRIMARY standard.
