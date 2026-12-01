# MasterCoder — Standards Index

Catalog of **authoritative** RFCs, ISO/IEC, NIST, OASIS, language specs, and platform guidelines across **all** MasterCoder tracks. Each track has a full module → spec table in its `REFERENCES.md`; every `LESSON.md` ends with a **Standards** section.

Paths use the topic-folder layout (`languages/`, `mobile/`, `systems/`, …). Old flat track root `security/` is now [`security/controls/`](./security/controls/).

| Track | Path | Key standards / RFCs | PRIMARY |
|-------|------|----------------------|---------|
| JavaScript / TypeScript | [`languages/js/`](./languages/js/) | [ECMA-262](https://tc39.es/ecma262/), [WHATWG HTML](https://html.spec.whatwg.org/)/[DOM](https://dom.spec.whatwg.org/)/[Fetch](https://fetch.spec.whatwg.org/), [RFC 6455](https://www.rfc-editor.org/rfc/rfc6455) WebSocket, [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) HTTP, [WCAG 2.2](https://www.w3.org/TR/WCAG22/), npm `package.json` / Node package entry points | ECMA-262 → [`languages/js/REFERENCES.md`](./languages/js/REFERENCES.md) |
| Rust | [`languages/rust/`](./languages/rust/) | [Rust Reference](https://doc.rust-lang.org/reference/), [Rustonomicon](https://doc.rust-lang.org/nomicon/), [rust-lang/rfcs](https://github.com/rust-lang/rfcs), Unicode, IEEE 754 | Rust Reference → [`languages/rust/REFERENCES.md`](./languages/rust/REFERENCES.md) |
| C | [`languages/c/`](./languages/c/) | ISO/IEC 9899:2011 (C11), ISO/IEC 9899:2018 (C17), [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/), [CERT C](https://wiki.sei.cmu.edu/confluence/display/c/SEI+CERT+C+Coding+Standard) | C11/C17 + POSIX → [`languages/c/REFERENCES.md`](./languages/c/REFERENCES.md) |
| C++ | [`languages/cpp/`](./languages/cpp/) | ISO/IEC 14882 (C++20), [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines), CERT C++ | C++20 + Core Guidelines → [`languages/cpp/REFERENCES.md`](./languages/cpp/REFERENCES.md) |
| Java | [`languages/java/`](./languages/java/) | [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html), [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html), JSR/JEP as relevant | JLS + JVMS → [`languages/java/REFERENCES.md`](./languages/java/REFERENCES.md) |
| Kotlin | [`languages/kotlin/`](./languages/kotlin/) | [Kotlin language specification](https://kotlinlang.org/spec/introduction.html), [KEEP](https://github.com/Kotlin/KEEP), coroutines KEEPs | Kotlin spec + KEEP → [`languages/kotlin/REFERENCES.md`](./languages/kotlin/REFERENCES.md) |
| Python | [`languages/python/`](./languages/python/) | [Language Reference](https://docs.python.org/3/reference/), PEPs ([8](https://peps.python.org/pep-0008/), [484](https://peps.python.org/pep-0484/), [492](https://peps.python.org/pep-0492/), [572](https://peps.python.org/pep-0572/), packaging 517/518/621/440), [PyPA](https://packaging.python.org/) | Lang Ref + PEPs → [`languages/python/REFERENCES.md`](./languages/python/REFERENCES.md) |
| Perl | [`languages/perl/`](./languages/perl/) | [perlpolicy](https://perldoc.perl.org/perlpolicy), [perldoc](https://perldoc.perl.org/) (`perlsyn`/`perlre`/…), CPAN/PAUSE, TAP | perlpolicy + perldoc → [`languages/perl/REFERENCES.md`](./languages/perl/REFERENCES.md) |
| Shell | [`languages/shell/`](./languages/shell/) | [POSIX.1 Shell Command Language](https://pubs.opengroup.org/onlinepubs/9699919799/utilities/V3_chap02.html), [Bash Reference Manual](https://www.gnu.org/software/bash/manual/) | POSIX Shell + Bash → [`languages/shell/REFERENCES.md`](./languages/shell/REFERENCES.md) |
| Zig | [`languages/zig/`](./languages/zig/) | [Zig Language Reference](https://ziglang.org/documentation/master/), Zig build system docs | Zig Language Reference → [`languages/zig/REFERENCES.md`](./languages/zig/REFERENCES.md) |
| Swift | [`languages/swift/`](./languages/swift/) | [The Swift Programming Language](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/), [Swift Evolution](https://github.com/apple/swift-evolution), SPM docs | Swift book + Evolution → [`languages/swift/REFERENCES.md`](./languages/swift/REFERENCES.md) |
| Dart | [`languages/dart/`](./languages/dart/) | [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf), [Effective Dart](https://dart.dev/effective-dart), pubspec / pub.dev | Dart spec + Effective Dart → [`languages/dart/REFERENCES.md`](./languages/dart/REFERENCES.md) |
| Flutter | [`mobile/flutter/`](./mobile/flutter/) | Flutter API / embedding docs, [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo), Dart spec, Material / Apple HIG, WCAG | Flutter style + Dart → [`mobile/flutter/REFERENCES.md`](./mobile/flutter/REFERENCES.md) |
| iOS | [`mobile/ios/`](./mobile/ios/) | [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/), [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/), [ATS](https://developer.apple.com/documentation/security/preventing_insecure_network_connections), [RFC 8252](https://www.rfc-editor.org/rfc/rfc8252) OAuth native, RFC 9110 | HIG + App Store → [`mobile/ios/REFERENCES.md`](./mobile/ios/REFERENCES.md) |
| Android | [`mobile/android/`](./mobile/android/) | [Android CDD](https://source.android.com/docs/compatibility/cdd), [Play policies](https://play.google.com/about/developer-content-policy/), Jetpack architecture / Compose guidelines, Keystore docs | CDD + Play + Jetpack → [`mobile/android/REFERENCES.md`](./mobile/android/REFERENCES.md) |
| Data structures & algorithms | [`languages/ds/`](./languages/ds/) | CLRS (*Introduction to Algorithms*), classic algorithm papers (light citations), [IEEE 754](https://standards.ieee.org/ieee/754/6210/) | CLRS + IEEE 754 → [`languages/ds/REFERENCES.md`](./languages/ds/REFERENCES.md) |

## How modules cite standards

Every module `LESSON.md` in these tracks ends with a **Standards** section: a **PRIMARY** pointer plus a relative link to that track’s `REFERENCES.md`.

## Cross-cutting RFCs often reused

| Topic | Citation |
|-------|----------|
| HTTP semantics | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) |
| WebSocket | [RFC 6455](https://www.rfc-editor.org/rfc/rfc6455) |
| OAuth 2.0 for native apps | [RFC 8252](https://www.rfc-editor.org/rfc/rfc8252) |
| Floating-point | [IEEE Std 754](https://standards.ieee.org/ieee/754/6210/) |
| Accessibility (web / multiplatform) | [WCAG 2.2](https://www.w3.org/TR/WCAG22/) |
| zlib / DEFLATE / gzip | [RFC 1950](https://datatracker.ietf.org/doc/html/rfc1950), [RFC 1951](https://datatracker.ietf.org/doc/html/rfc1951), [RFC 1952](https://datatracker.ietf.org/doc/html/rfc1952) |

## Domain / systems tracks

Every domain track also has `REFERENCES.md` at its root (module → RFC/ISO/OASIS/NIST table) and `## Standards` on each LESSON.

| Track | Key standards / RFCs | Catalog |
|-------|----------------------|---------|
| Networking | RFC 791/8200 (IP), 768/9293 (UDP/TCP), 1035 DNS, 8446 TLS | [`networks/networking/REFERENCES.md`](./networks/networking/REFERENCES.md) |
| Protocols | RFC 9110/9112/9113 HTTP, 6455 WS, 3261 SIP, 4253 SSH, 7252 CoAP; OASIS MQTT/AMQP | [`networks/protocols/REFERENCES.md`](./networks/protocols/REFERENCES.md) |
| Wireless | ISO/IEC 14443, Bluetooth Core Spec, IEEE 802.11 | [`networks/wireless/REFERENCES.md`](./networks/wireless/REFERENCES.md) |
| Firewall + proxy | NIST SP 800-41; RFC 791/8200/793/1918; RFC 7230/9110; PCI DSS segmentation (high-level) | [`networks/firewall-proxy/REFERENCES.md`](./networks/firewall-proxy/REFERENCES.md) |
| API gateway | RFC 9110; RFC 7519 JWT; OpenAPI 3.x; OWASP API Security Top 10; Envoy/Kong concepts (industry) | [`networks/api-gateway/REFERENCES.md`](./networks/api-gateway/REFERENCES.md) |
| IP services | RFC 792 ICMP; 1035 DNS; 4034 DNSSEC; 2131 DHCP; 8415 DHCPv6; 5905 NTP; 4271 BGP; 3416 SNMP | [`networks/ip-services/REFERENCES.md`](./networks/ip-services/REFERENCES.md) |
| Messaging / SMSC | SMPP 3.4/5.0; 3GPP TS 23.040 / GSM 03.40; OASIS AMQP/MQTT; RFC 6120/6121 XMPP; RFC 2104 HMAC | [`networks/messaging/REFERENCES.md`](./networks/messaging/REFERENCES.md) |
| Secrets / HSM / SE | NIST SP 800-57; PKCS#11; GlobalPlatform SE; FIPS 140-3 (high-level); Vault concepts (industry); RFC 7516 JWE | [`security/secrets-hsm/REFERENCES.md`](./security/secrets-hsm/REFERENCES.md) |
| VA assessment | CVSS v3.1; NIST SP 800-115; CVE/NVD; CIS (high-level); Tenable.sc/VM workflow vocabulary (industry) | [`security/va-assessment/REFERENCES.md`](./security/va-assessment/REFERENCES.md) |
| PKI + V2X PKI | RFC 5280; RFC 6960 OCSP; RFC 6962 CT; IEEE 1609.2; ETSI TS 103 097 / 102 941; SCMS (industry) | [`security/pki-v2x/REFERENCES.md`](./security/pki-v2x/REFERENCES.md) |
| Messaging (ext) | RFC 5321 SMTP; 3501 IMAP; 2045/2046 MIME; STOMP; NATS; Kafka protocol; FIX; Matrix; ActivityPub; RFC 1459 IRC; RFC 8030 WebPush | [`networks/messaging-ext/REFERENCES.md`](./networks/messaging-ext/REFERENCES.md) |
| IAM / identity | RFC 6749/6750 OAuth; RFC 7519 JWT; OIDC Core; WebAuthn/FIDO2; SAML 2.0; SCIM 7643/7644; NIST SP 800-63 | [`security/iam-identity/REFERENCES.md`](./security/iam-identity/REFERENCES.md) |
| LLM / AI engineering | OWASP LLM Top 10; NIST AI RMF; JSON Schema; OpenTelemetry GenAI (industry); RAG practice | [`engineering/llm-ai/REFERENCES.md`](./engineering/llm-ai/REFERENCES.md) |
| Digital forensics | NIST SP 800-86; ISO/IEC 27037; RFC 3227 (high-level); ACPO practice; FAT/NTFS/ext; PCAP; Volatility concepts | [`security/digital-forensics/REFERENCES.md`](./security/digital-forensics/REFERENCES.md) |
| SQL / RDBMS | SQL standard (high-level); Postgres concepts; ANSI isolation; OWASP SQLi defensive | [`data/sql-rdbms/REFERENCES.md`](./data/sql-rdbms/REFERENCES.md) |
| Containers / Kubernetes | OCI Image Spec; Kubernetes API; CRI; RBAC | [`systems/containers-k8s/REFERENCES.md`](./systems/containers-k8s/REFERENCES.md) |
| CI/CD supply chain | SLSA; in-toto; SPDX/CycloneDX; Sigstore; NIST SSDF | [`engineering/cicd-supply-chain/REFERENCES.md`](./engineering/cicd-supply-chain/REFERENCES.md) |
| WebRTC | RFC 8829 JSEP; RFC 8445 ICE; RFC 3550 RTP; RFC 3711 SRTP; WebRTC W3C | [`networks/webrtc/REFERENCES.md`](./networks/webrtc/REFERENCES.md) |
| IP protection (AI age) | SPDX; copyright/Berne (high-level); EU AI Act transparency; NIST AI RMF; OWASP LLM; model cards | [`security/ip-ai-protection/REFERENCES.md`](./security/ip-ai-protection/REFERENCES.md) |
| Fast query parsers | RFC 4180 CSV; RFC 8259 JSON; SQL/JQL industry; Unicode TR#31 (light) | [`data/fast-query-parsers/REFERENCES.md`](./data/fast-query-parsers/REFERENCES.md) |
| DPI pipeline (authorized) | RFC 791/8200/793; RFC 9110; RFC 8446; NIST SP 800-94; AEAD; PCAP | [`networks/dpi-pipeline/REFERENCES.md`](./networks/dpi-pipeline/REFERENCES.md) |
| Unified logging | OpenTelemetry Logs; ECS concepts; RFC 5424; W3C Trace Context; RFC 8259; OWASP logging | [`engineering/unified-logging/REFERENCES.md`](./engineering/unified-logging/REFERENCES.md) |
| Health & monitoring | K8s probes; Prometheus/OpenMetrics; Google SRE SLI/SLO; OpenTelemetry metrics | [`engineering/health-monitoring/REFERENCES.md`](./engineering/health-monitoring/REFERENCES.md) |
| SCA / OSS risk | SPDX; CycloneDX; purl-spec; CVE/NVD; CVSS; OpenChain; NIST SSDF; OWASP Dependency-Check concepts | [`security/sca-oss-risk/REFERENCES.md`](./security/sca-oss-risk/REFERENCES.md) |
| Binary | System V ELF, ITU-T X.690, protobuf encoding | [`systems/binary/REFERENCES.md`](./systems/binary/REFERENCES.md) |
| Embedded | ISO/IEC 9899, I²C UM10204, IEC 61508 | [`systems/embedded/REFERENCES.md`](./systems/embedded/REFERENCES.md) |
| Sysprog | POSIX.1-2017, OCI Runtime Spec | [`systems/sysprog/REFERENCES.md`](./systems/sysprog/REFERENCES.md) |
| Compute | IEEE 754, Khronos Vulkan/OpenCL | [`systems/compute/REFERENCES.md`](./systems/compute/REFERENCES.md) |
| RE & debug | DWARF, System V AMD64 ABI | [`systems/re-debug/REFERENCES.md`](./systems/re-debug/REFERENCES.md) |
| Data formats | RFC 8259 JSON, 4180 CSV; X.680/X.690 ASN.1 BER/CER/DER; X.691 PER; X.693 XER; X.696 OER/COER; X.697 JER — see also [`data/data-formats/ASN1_ENCODING.md`](./data/data-formats/ASN1_ENCODING.md) | [`data/data-formats/REFERENCES.md`](./data/data-formats/REFERENCES.md) |
| Schema codegen | ITU-T X.680 (types) + X.690/X.691/X.696 encodings; industry asn1c / OSS / protoc / OpenAPI Generator / JSON Schema — pipeline mental model, not a toolchain replacement; cross-link [`data/data-formats/ASN1_ENCODING.md`](./data/data-formats/ASN1_ENCODING.md) | [`data/schema-codegen/REFERENCES.md`](./data/schema-codegen/REFERENCES.md) |
| IoT + OT | OASIS MQTT; Modbus; OPC UA / IEC 62541; IEC 62443 | [`iot/iot-ot/REFERENCES.md`](./iot/iot-ot/REFERENCES.md) |
| Crypto | FIPS 180-4/186-5/198-1; RFC 5869/7748/8032/8446; NIST SP 800-186 | [`security/crypto/REFERENCES.md`](./security/crypto/REFERENCES.md) |
| Security controls | OWASP ASVS/Top 10; NIST SSDF SP 800-218; CWE | [`security/controls/REFERENCES.md`](./security/controls/REFERENCES.md) |
| Secure SDLC | NIST SSDF; OWASP SAMM; ISO/IEC 27034 | [`security/secure-sdlc/REFERENCES.md`](./security/secure-sdlc/REFERENCES.md) |
| AppSec assessment | PTES; OWASP WSTG; CVSS v3.1 | [`security/appsec-assessment/REFERENCES.md`](./security/appsec-assessment/REFERENCES.md) |
| SE / Architecture | ISO/IEC/IEEE 42010; ISO 12207 | [`engineering/se-arch/REFERENCES.md`](./engineering/se-arch/REFERENCES.md) |
| Data systems | RESP; Kafka protocol; OpenTelemetry; RFC 9111 | [`data/data-systems/REFERENCES.md`](./data/data-systems/REFERENCES.md) |
| SDK / Libraries | SemVer 2.0; Cargo Book; OpenAPI; SPDX/REUSE; Keep a Changelog; RFC 9110/6750; JPMS/javadoc (light) | [`engineering/sdk-libraries/REFERENCES.md`](./engineering/sdk-libraries/REFERENCES.md) |
| Assembly | AAPCS64; Apple ARM64 ABI; Arm ARM (A64/NEON); System V AMD64 ABI (mental); GCC/Clang extended asm | [`systems/assembly/REFERENCES.md`](./systems/assembly/REFERENCES.md) |
| Compression | **RFC 1950** (zlib), **RFC 1951** (DEFLATE), **RFC 1952** (gzip); ISO 3309 CRC-32 | [`data/compression/REFERENCES.md`](./data/compression/REFERENCES.md) |
| FFmpeg / media | **ISO/IEC 14496-12** (ISO BMFF); ITU-T H.264/H.265 NAL high-level; ISO/IEC 13818-1; ISO/IEC 14496-15; FFmpeg docs | [`media/ffmpeg/REFERENCES.md`](./media/ffmpeg/REFERENCES.md) |
| Malware analysis (defensive) | NIST SP 800-61; PE/COFF; ELF; FIPS 180-4; ISO 32000 / MS-CFB triage; MITRE ATT&CK / Sigma (mapping) | [`security/malware-analysis/REFERENCES.md`](./security/malware-analysis/REFERENCES.md) |
| Purple team (authorized) | MITRE ATT&CK; NIST SP 800-61; Cyber Kill Chain; PTES; NIST CSF | [`security/purple-team/REFERENCES.md`](./security/purple-team/REFERENCES.md) |
| Game development (engine core) | **Glenn Fiedler Fix Your Timestep!**; **IEEE 754**; **glTF 2.0** (Khronos) asset IR; ECS/DOD (Mike Acton / Unity DOTS concepts); Valve Source snapshot interp (industry); RFC 3550 timing analogy | [`games/game-dev/REFERENCES.md`](./games/game-dev/REFERENCES.md) |
| Ledger & payments | Double-entry practice; ISO 4217 minor units; PCI DSS scope awareness (no PAN in labs) | [`data/ledger-payments/REFERENCES.md`](./data/ledger-payments/REFERENCES.md) |
| Chaos & load | Google SRE workbook; principles of chaos engineering; resilience patterns | [`engineering/chaos-load/REFERENCES.md`](./engineering/chaos-load/REFERENCES.md) |
| Classical ML & CV | Classification metrics; Model Cards; classical CV (IoU/NMS) — host CPU | [`engineering/ml-cv/REFERENCES.md`](./engineering/ml-cv/REFERENCES.md) |
| Windows sysprog (façades) | Win32 conceptual docs; PE/COFF; ACL/SID; path limits — host sketches | [`systems/windows-sysprog/REFERENCES.md`](./systems/windows-sysprog/REFERENCES.md) |
| Socket programming | POSIX.1 sockets/poll/getaddrinfo; RFC 3493; Stevens UNP | [`networks/socket-programming/REFERENCES.md`](./networks/socket-programming/REFERENCES.md) |
| Networking / TCP/IP (deep) | RFC 791/8200; RFC 9293; RFC 5681; RFC 1191/8201; RFC 7323 | [`networks/networking/REFERENCES.md`](./networks/networking/REFERENCES.md) |
| Web2 platform | RFC 6454 Origin; RFC 6265bis cookies; RFC 9110/9111; Fetch CORS; OWASP CSRF/Secure Headers | [`engineering/web2/REFERENCES.md`](./engineering/web2/REFERENCES.md) |
| Blockchain fundamentals | Hash chaining / Merkle; Bitcoin/Ethereum conceptual models; NIST hash; fee/reorg practice — no mainnet keys | [`security/blockchain/REFERENCES.md`](./security/blockchain/REFERENCES.md) |
| Smart contracts (EVM façades) | Solidity ABI/storage; EIP-20; EIP-1967 proxy; CEI/reentrancy patterns — defensive host façades | [`security/smart-contracts/REFERENCES.md`](./security/smart-contracts/REFERENCES.md) |
| Docker engine | Dockerfile reference; BuildKit cache; Compose spec; Registry HTTP API V2; OCI Image/Runtime — no live daemon | [`systems/docker/REFERENCES.md`](./systems/docker/REFERENCES.md) |
| Unix programming (APUE) | POSIX.1-2017 file I/O/stat/dirent/fcntl/wait/rlimit/clocks; Stevens & Rago APUE | [`systems/unix-programming/REFERENCES.md`](./systems/unix-programming/REFERENCES.md) |
| RPC systems | JSON-RPC 2.0; gRPC over HTTP/2 (RFC 9113); RFC 6750 Bearer; status/retry/deadline practice | [`networks/rpc/REFERENCES.md`](./networks/rpc/REFERENCES.md) |
| Enterprise wire (P0–P2) | RFC 2865/6733/1928/7348/8926/8484/7858/5424/8555/4511/6241/8040; RESP; MS-SMB2; Postgres FE/BE | [`networks/enterprise-wire/REFERENCES.md`](./networks/enterprise-wire/REFERENCES.md) |

**Policy:** Prefer normative text (IETF / ISO / OASIS / NIST / Khronos / vendor ABI). When no single standard exists, LESSONS mark **industry practice** and still point at the closest authoritative source.
| P2P systems | Peer protocols; Kademlia XOR; BitTorrent-like piece selection — host façades | [`networks/p2p/REFERENCES.md`](./networks/p2p/REFERENCES.md) |
| BDD | Gherkin/Cucumber practice; living documentation | [`engineering/bdd/REFERENCES.md`](./engineering/bdd/REFERENCES.md) |
| Extreme Programming | XP/TDD practices (Beck); CI green-main gates | [`engineering/extreme-programming/REFERENCES.md`](./engineering/extreme-programming/REFERENCES.md) |
| Memory management | Allocator/arena practice; generation-tag UAF sketches | [`systems/memory-management/REFERENCES.md`](./systems/memory-management/REFERENCES.md) |
| Thread safety | Mutex ordering; atomics memory-order labels; ABA | [`systems/thread-safety/REFERENCES.md`](./systems/thread-safety/REFERENCES.md) |
| Async & parallel | Futures/structured concurrency; work-stealing; backpressure | [`engineering/async-parallel/REFERENCES.md`](./engineering/async-parallel/REFERENCES.md) |
| Error handling & exceptions | Result/errno/envelopes/redaction/breakers — host façades | [`engineering/error-handling/REFERENCES.md`](./engineering/error-handling/REFERENCES.md) |
| HOTP / TOTP / CAPTCHA | RFC 4226/6238 OTP; defensive CAPTCHA issue/verify/lockout | [`security/otp-captcha/REFERENCES.md`](./security/otp-captcha/REFERENCES.md) |
| Runtime debugging | ptrace attach SM; Valgrind/ASan reports; core/minidump; dump redaction | [`systems/runtime-debug/REFERENCES.md`](./systems/runtime-debug/REFERENCES.md) |
