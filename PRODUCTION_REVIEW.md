# MasterCoder — production problems review (by topic group)

Review date: 2026-12-01. Companion to [`GAPS_REVIEW.md`](./GAPS_REVIEW.md) and [`TRACK_AUDIT.md`](./TRACK_AUDIT.md).

Scope: **real-world production failure modes** the curriculum already drills, and **critical remaining gaps**, grouped by the new topic folders. Paths below use the reorganized layout.

**Policy reminder:** domain tracks stay on **Rust / C / C++** only.

---

## `languages/`

### Already covered (concrete modules)

| Concern | Examples |
|---------|----------|
| Graceful shutdown / cancel / drain | [`languages/js/20-node-shutdown`](./languages/js/20-node-shutdown/), [`languages/rust/20-graceful-shutdown`](./languages/rust/20-graceful-shutdown/), [`languages/python/19-asyncio-shutdown`](./languages/python/19-asyncio-shutdown/), [`languages/c/18-signals-shutdown`](./languages/c/18-signals-shutdown/), [`languages/cpp/17-stop-token-shutdown`](./languages/cpp/17-stop-token-shutdown/), [`languages/zig/13-io-evented-shutdown`](./languages/zig/13-io-evented-shutdown/) |
| Backpressure | [`languages/c/19-sockets-backpressure`](./languages/c/19-sockets-backpressure/), [`languages/kotlin/15-flow-backpressure`](./languages/kotlin/15-flow-backpressure/) |
| Observability façades | [`languages/js/21-observability`](./languages/js/21-observability/), [`languages/rust/19-otel-metrics`](./languages/rust/19-otel-metrics/), [`languages/python/16-observability`](./languages/python/16-observability/), [`languages/dart/19-observability`](./languages/dart/19-observability/) |
| Resilience beyond retry | [`languages/java/16-resilience-bulkhead`](./languages/java/16-resilience-bulkhead/), [`languages/kotlin/16-resilience`](./languages/kotlin/16-resilience/), [`languages/cpp/18-resilience`](./languages/cpp/18-resilience/), [`languages/swift/15-resilience`](./languages/swift/15-resilience/), [`languages/zig/14-resilience`](./languages/zig/14-resilience/) |
| Config / feature flags | [`languages/js/22-config-flags`](./languages/js/22-config-flags/), [`languages/rust/21-config-flags`](./languages/rust/21-config-flags/), [`languages/python/18-config-flags`](./languages/python/18-config-flags/) |
| Production failure catalogs | `*-production-issues` / ops modules across C/C++/JS/Rust/Java/Kotlin/Python/Perl/Shell/Swift/Zig/Dart |

### Critical remaining gaps (ranked)

1. **Real exporters / CI fuzz** — OTel exporters, `cargo fuzz` / libFuzzer CI, and secret-manager drills are still in-process façades on most language tracks.
2. **Uniform shutdown + backpressure** — Perl/Shell/Swift/Dart lack first-class socket/reactor backpressure labs comparable to C/Kotlin; Shell/Perl ops cover pipelines more than long-lived servers.
3. **Schema / migration production** — Java has transactions/migrations; most other language tracks do not drill online schema cutovers or dual-write failure.
4. **Capstone harnesses** — all `projects/*/BRIEF.md` still BRIEF-only (no starter servers to break under load).

---

## `mobile/`

### Already covered

| Concern | Examples |
|---------|----------|
| Crash / ANR / perf fingerprints | [`mobile/android/14-production-anr-crash`](./mobile/android/14-production-anr-crash/), [`mobile/ios/14-production-crash-perf`](./mobile/ios/14-production-crash-perf/), [`mobile/flutter/15-production-issues`](./mobile/flutter/15-production-issues/) |
| Lifecycle / background / cancellation | iOS actors & task cancel; Android WorkManager-style models; Flutter isolate / lifecycle modules |
| Store delivery gates | App Store / Play staged delivery modules in ios/android tracks |
| Security sketches | ATS/Keychain (iOS), Keystore (Android), Flutter secure storage / channel hygiene |

### Critical remaining gaps (ranked)

1. **Crash symbolication & release mapping** — no end-to-end dSYM/ProGuard/R8 + upload pipeline lab; breadcrumbs stay local façades.
2. **ANR root-cause depth** — Android ANR module exists; missing binder/main-thread stall reproduction with traces comparable to production bugreports.
3. **Push / background partial failure** — token rotation, silent-push quotas, and OS kill under memory pressure are thin.
4. **KMP / multiplatform delivery** — Kotlin multiplatform and Flutter desktop crash parity remain sketches.

---

## `systems/`

### Already covered

| Concern | Examples |
|---------|----------|
| Signals / EINTR / partial I/O | [`systems/sysprog/01-signals-handlers`](./systems/sysprog/01-signals-handlers/), [`systems/sysprog/11-errors-eintr-partial`](./systems/sysprog/11-errors-eintr-partial/) |
| Observability / crash triage | [`systems/sysprog/10-observability-procfs-sketch`](./systems/sysprog/10-observability-procfs-sketch/), [`systems/re-debug/13-production-crash-triage`](./systems/re-debug/13-production-crash-triage/) |
| Parser / fuzz mindset | [`systems/binary/13-xp-testing-fuzz-parsers`](./systems/binary/13-xp-testing-fuzz-parsers/) |
| Contention / ABI / embedded field failures | [`systems/compute/14-production-contention`](./systems/compute/14-production-contention/), [`systems/assembly/14-production-abi-stable`](./systems/assembly/14-production-abi-stable/), [`systems/embedded/14-production-issues`](./systems/embedded/14-production-issues/) |

### Critical remaining gaps (ranked)

1. **Graceful process shutdown in reactors** — sysprog has signals/EINTR; missing full drain + connection close orchestration under `SO_REUSEPORT` / worker pools.
2. **coredump → symbolicated triage CI** — re-debug crash triage is educational; no Build-ID/debuginfod-style pipeline.
3. **Fuzz in CI with corpus growth** — binary fuzz harnesses are local; no persistent corpus / coverage gate.
4. **OTA / brownout realism (embedded)** — host-sim HAL covers patterns; power-fail mid-write and A/B slot rollback need deeper failure injection.

---

## `networks/`

### Already covered

| Concern | Examples |
|---------|----------|
| Partial failure | [`networks/networking/14-production-partial-fail`](./networks/networking/14-production-partial-fail/), [`networks/protocols/14-production-partial-parse`](./networks/protocols/14-production-partial-parse/) |
| Observability delivery | [`networks/networking/16-delivery-observability`](./networks/networking/16-delivery-observability/) |
| RF / coex production issues | [`networks/wireless/12-production-issues`](./networks/wireless/12-production-issues/) |
| Golden frames / defensive parsing | protocols + networking packet labs |
| Firewall / proxy control plane | [`networks/firewall-proxy/`](./networks/firewall-proxy/) ACL → stateful/NAT/zones → L7/WAF → proxy → change control |
| API gateway edge | [`networks/api-gateway/`](./networks/api-gateway/) route → auth → rate limit → breaker → canary |
| IP services protocols | [`networks/ip-services/`](./networks/ip-services/) DNS/DHCP/NTP/BGP/SNMP goldens |
| Messaging / SMSC | [`networks/messaging/`](./networks/messaging/) SMPP → SMSC → TPDU → bus/webhooks |
| Messaging (ext) | [`networks/messaging-ext/`](./networks/messaging-ext/) SMTP/IMAP/MIME → STOMP/NATS/Kafka/FIX/push |
| Authorized DPI | [`networks/dpi-pipeline/`](./networks/dpi-pipeline/) lossless parse → rewrite → TLS/AEAD policy |

### Critical remaining gaps (ranked)

1. **Backpressure across L4↔L7** — TCP window / app read-loop coupling under slow consumers is under-taught vs parse correctness.
2. **TLS session / pinning production failures** — framing + TLS-terminate *policy* labs exist; pin rotation, middlebox breakage, and ticket lifetime incidents are thin.
3. **Multi-path / brownout routing** — ECMP sketches exist; missing sustained partial partition + retry amplification drills.
4. **Wireless cert/interop** — host-sim only; no captured airtime contention or SE applet update failure modes beyond sketches.
5. **Live appliance / dataplane** — firewall-proxy and api-gateway are host rule engines; no nftables/Envoy/Kong integration harness yet.

---

## `data/`

### Already covered

| Concern | Examples |
|---------|----------|
| Schema evolution | [`data/data-formats/09-schema-evolution`](./data/data-formats/09-schema-evolution/), [`data/schema-codegen/11-versioning-compat`](./data/schema-codegen/11-versioning-compat/) |
| Backpressure / partial messages / parser DoS | [`data/data-formats/11-backpressure-parsers`](./data/data-formats/11-backpressure-parsers/), [`data/data-formats/14-production-partial-messages`](./data/data-formats/14-production-partial-messages/), [`data/data-formats/15-security-parser-dos`](./data/data-formats/15-security-parser-dos/) |
| Messaging backpressure / SLOs / HA failures | [`data/data-systems/04-backpressure-flow-control`](./data/data-systems/04-backpressure-flow-control/), [`data/data-systems/14-observability-slos`](./data/data-systems/14-observability-slos/), [`data/data-systems/16-production-failures`](./data/data-systems/16-production-failures/) |
| Compression bombs | [`data/compression/14-security-zip-bomb-awareness`](./data/compression/14-security-zip-bomb-awareness/) |
| Schema registry sketch | [`data/data-formats/16-delivery-schema-registry-sketch`](./data/data-formats/16-delivery-schema-registry-sketch/) |
| SQL / RDBMS | [`data/sql-rdbms/`](./data/sql-rdbms/) isolation/MVCC/WAL/online DDL/PITR |
| Lossless query parsers | [`data/fast-query-parsers/`](./data/fast-query-parsers/) spans → CSV/SQL/JQL → streaming/bench |

### Critical remaining gaps (ranked)

1. **Online schema cutover under live traffic** — sql-rdbms expand/contract exists; dual-read/dual-write brownout drills still thin.
2. **Poison-message / DLQ topology** — data-systems HA covers many failures; dead-letter + replay idempotency under partial commit needs a dedicated lab.
3. **Registry / compatibility CI gates** — registry is a sketch; no enforced FULL_TRANSITIVE-style check in a pipeline façade.
4. **Production Jira/DB wire adapters** — fast-query-parsers are host grammars; no live JQL/JDBC harness.

---

## `media/`

### Already covered

| Concern | Examples |
|---------|----------|
| Partial containers / timelines | [`media/ffmpeg/14-production-partial`](./media/ffmpeg/14-production-partial/) |
| Media parser DoS caps | [`media/ffmpeg/15-security-parser-dos`](./media/ffmpeg/15-security-parser-dos/) |
| PTS/DTS, NAL/BMFF, filter mental models | modules `02`–`12` in [`media/ffmpeg/`](./media/ffmpeg/) |

### Critical remaining gaps (ranked)

1. **Realtime jitter / clock drift** — timeline labs exist; missing A/V desync under clock discontinuity and live catch-up policies.
2. **Hardware accel failure fallback** — hwaccel awareness sketch; no forced fallback under device-lost mid-stream.
3. **Remux vs re-encode cost / cancellation** — pipeline graph is mental; cooperative cancel under large remux needs hardening.
4. **Malicious box graphs** — DoS caps help; cyclic/`stco` abuse corpora and streaming reject policies can expand.

---

## `games/`

### Already covered

| Concern | Examples |
|---------|----------|
| Fixed timestep / spiral-of-death | [`games/game-dev/01-game-loop-fixed-timestep`](./games/game-dev/01-game-loop-fixed-timestep/) |
| Frame budgets / profiling hooks | [`games/game-dev/00-gamedev-mindset`](./games/game-dev/00-gamedev-mindset/), [`games/game-dev/15-perf-budgets-profiling-hooks`](./games/game-dev/15-perf-budgets-profiling-hooks/) |
| Snapshot interpolation | [`games/game-dev/13-netcode-snapshot-interp`](./games/game-dev/13-netcode-snapshot-interp/) |
| Versioned save migrate | [`games/game-dev/16-production-save-load-versioned`](./games/game-dev/16-production-save-load-versioned/) |
| Build profile feature flags | [`games/game-dev/17-delivery-build-configs`](./games/game-dev/17-delivery-build-configs/) |

### Critical remaining gaps (ranked)

1. **GPU/device-lost / resize recovery** — intentional: labs are host-core only; wgpu/Vulkan/Metal delivery remains future work.
2. **Rollback netcode / interest management** — snapshot lerp sketch present; full prediction-rollback and relevancy not drilled.
3. **Asset cook pipeline CI** — magic→handle IR exists; no cook-graph / content-hash cache invalidation lab.
4. **Audio thread realtime guarantees** — bus ducking is data-only; no lock-free ring / xrun budget harness.

---

## `security/`

**Note:** the old flat `security/` track is now [`security/controls/`](./security/controls/).

### Already covered

| Concern | Examples |
|---------|----------|
| SBOM / supply chain | [`security/controls/06-supply-chain-sbom`](./security/controls/06-supply-chain-sbom/), [`security/secure-sdlc/05-dependency-sbom-cve`](./security/secure-sdlc/05-dependency-sbom-cve/), [`security/secure-sdlc/14-release-attestation`](./security/secure-sdlc/14-release-attestation/) |
| RoE / ethics gate | [`security/appsec-assessment/00-ethics-authorization`](./security/appsec-assessment/00-ethics-authorization/), [`security/malware-analysis/00-ethics-safe-handling`](./security/malware-analysis/00-ethics-safe-handling/), [`security/purple-team/00-ethics-authorization-purple`](./security/purple-team/00-ethics-authorization-purple/) |
| Purple inject→detect / AAR | [`security/purple-team/11-purple-loop-inject-detect`](./security/purple-team/11-purple-loop-inject-detect/), [`security/purple-team/15-delivery-after-action-report`](./security/purple-team/15-delivery-after-action-report/) |
| Incident / vuln SLA | [`security/controls/15-incident-response-sketch`](./security/controls/15-incident-response-sketch/), [`security/secure-sdlc/15-incident-vuln-mgmt`](./security/secure-sdlc/15-incident-vuln-mgmt/) |
| Crypto production misuse | [`security/crypto/13-production-issues`](./security/crypto/13-production-issues/) (+ ECC `16`–`19`) |
| Rate-limit / DDoS defense | [`security/controls/09-ddos-rate-limit-defense`](./security/controls/09-ddos-rate-limit-defense/) |
| Vault / HSM / SE | [`security/secrets-hsm/`](./security/secrets-hsm/) KV/lease → PKCS#11 → SE → rotation/zeroize |
| Authorized VA (scanner workflow) | [`security/va-assessment/`](./security/va-assessment/) assets → scan IR → CVSS/SLA → FP → continuous VA |
| PKI + V2X PKI | [`security/pki-v2x/`](./security/pki-v2x/) X.509/CRL/OCSP/CT → 1609.2/ETSI/SCMS → trust-store |
| IAM / identity | [`security/iam-identity/`](./security/iam-identity/) OAuth/JWT/FIDO → KYC → BYOD → SCIM → access review |
| Digital forensics | [`security/digital-forensics/`](./security/digital-forensics/) custody → FS/timeline → memory/PCAP → report/seal |
| IP protection (AI age) | [`security/ip-ai-protection/`](./security/ip-ai-protection/) provenance → SPDX → output/RAG ACL → release |
| SCA / OSS risk (Black Duck–class) | [`security/sca-oss-risk/`](./security/sca-oss-risk/) inventory → license/CVE → SBOM → CI/ASPM gates |

### Critical remaining gaps (ranked)

1. **Attestation consumers** — release attestation modules emit/check façades; missing verifier-in-deploy (admission) failure drills.
2. **Secret-manager rotation under dual readers** — secrets-hsm covers dual-write windows; live rotate + stale-reader brownout vs real Vault/HSM still thin.
3. **RoE scope creep / evidence chain** — ethics modules exist; chain-of-custody and out-of-scope handling under time pressure need more practice reps.
4. **Malware analysis → detection deploy** — IR handoff maps exist; no Sigma/YARA promote-to-prod false-positive loop.
5. **Live scanner integration** — va-assessment is fixture/IR; no Tenable/Nessus connector harness.

---

## `engineering/`

### Already covered

| Concern | Examples |
|---------|----------|
| API versioning | [`engineering/se-arch/07-api-design-versioning`](./engineering/se-arch/07-api-design-versioning/), [`engineering/sdk-libraries/02-semver-compat`](./engineering/sdk-libraries/02-semver-compat/) |
| Observability / SRE sketch | [`engineering/se-arch/10-observability-sre-sketch`](./engineering/se-arch/10-observability-sre-sketch/) |
| Incidents / postmortems | [`engineering/se-arch/13-production-incidents-postmortem`](./engineering/se-arch/13-production-incidents-postmortem/) |
| SDK supply chain / publish | [`engineering/sdk-libraries/15-security-supply-chain`](./engineering/sdk-libraries/15-security-supply-chain/), [`engineering/sdk-libraries/16-delivery-publish`](./engineering/sdk-libraries/16-delivery-publish/) |
| LLM / AI engineering | [`engineering/llm-ai/`](./engineering/llm-ai/) prompts → tools/RAG → eval → safety → cost → prompt versioning |
| Unified logging | [`engineering/unified-logging/`](./engineering/unified-logging/) JSON/ECS/OTel → correlate → redact → route |
| Health & monitoring | [`engineering/health-monitoring/`](./engineering/health-monitoring/) probes → Prom IR → SLI/SLO/burn → alerts |

### Critical remaining gaps (ranked)

1. **Breaking-change blast radius** — SemVer detector exists; missing multi-repo consumer CI matrix that fails on accidental breaks.
2. **Partial dependency outage in SDK clients** — HTTP SDK retries/hooks exist; hedge/timeouts under dependency brownout need explicit labs.
3. **Platform golden signals** — SRE sketch is light vs real SLI/SLO error-budget burn alerting.
4. **FFI ABI freeze tests** — FFI sketch present; no automated ABI diff gate across releases.
5. **Live model providers** — llm-ai is fixture/mock; no OpenAI/vLLM integration harness or red-team eval against real models.

---

## `iot/`

### Already covered

| Concern | Examples |
|---------|----------|
| Fleet / edge production issues | [`iot/iot-ot/15-production-issues`](./iot/iot-ot/15-production-issues/), delivery/fleet modules |
| Protocol / safety / compliance logging | MQTT/Modbus/OPC-minded modules; [`iot/iot-ot/16-compliance-logging`](./iot/iot-ot/16-compliance-logging/) |
| Anomaly basics | [`iot/iot-ot/12-anomaly-basics`](./iot/iot-ot/12-anomaly-basics/) |

### Critical remaining gaps (ranked)

1. **Store-and-forward under partition** — edge buffering sketches; missing durable queue + poison/replay with clock skew.
2. **Safety interlock false trip vs miss** — safety mindset present; SIL-style proof obligations stay documentary.
3. **Fleet staged rollout / brick recovery** — delivery-fleet exists; canary brick + forced rollback under mixed firmware needs depth.
4. **OT change windows / RoE** — overlap with appsec ethics; OT-specific authorized change control drills are light.

---

## Cross-cutting top gaps (repo-wide)

1. Capstones remain **BRIEF-only** (no load/chaos harnesses).
2. Observability / SBOM / attestation / fuzz labs are mostly **in-process façades**, not exporter/CI-integrated.
3. **Partial failure + backpressure** depth varies sharply by track (strongest in data-formats, networking, language shutdown modules).
4. Mobile **symbolication / ANR traces** and media **realtime drift** are the largest platform-specific holes.
5. Security **admission-time attestation** and **secret rotation brownouts** are the largest controls-stack holes.

See also: [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md) · [`TRACK_AUDIT.md`](./TRACK_AUDIT.md) · [`GAPS_REVIEW.md`](./GAPS_REVIEW.md).
