# MasterCoder — production / hard-way gap review

Review date: 2026-11-30. Curriculum goal: learn the hard way + advanced production use.

## Verdict

Spine is strong (language → SOLID/patterns → XP → production → toolchain → security → delivery).
JS / Rust / Dart / Flutter were already deepest. Systems and JVM/script tracks were thin on
ops-facing runtime (signals, drain, observability, resilience beyond retry, fuzz, config).

**Filled in this pass** (complete reference labs + LESSON + tests):

| Track | New modules |
|-------|-------------|
| `perl/` | Full track (15 modules) — new |
| `shell/` | Full track (14 modules) — new |
| `embedded/` | Full track (17 modules, host-sim HAL) — new |
| `wireless/` | NFC / BLE / Wi-Fi contactless+RF (host-sim) — new |
| `binary/` | Bits → ELF/PE/Mach-O → parsers — new |
| `sysprog/` | Unix system programming (portable reactor) — new |
| `crypto/` | Applied cryptography — **migrated to Rust** (was Python) |
| `data-systems/` | Queues/cache/vector/HA — **Rust** (was Python) |
| `iot-ot/` | IoT + OT — **Rust** (was Python) |
| `se-arch/` | SE & architecture — **Rust** (was Python) |
| `compute/` | Mem/IO/CPU/GPU — **C11 only** (Python GPU sims removed) |
| `networking/` | Packets, routing, PCAP — C |
| `protocols/` | HTTP/WS/MQTT/SIP/SSH/AMQP/CoAP/gRPC — C — new |
| `re-debug/` | Debugging & educational RE — C |
| `security/` | Defensive security — **Rust** (was Python) |
| `data-formats/` | Streams, JSON, protobuf, ASN.1 — Rust |
| `binary/` | Bitwise deepened (`00-03`/`00-04` + `15-bitwise-advanced`) |

**Domain language policy:** non-language-specific tracks use **Rust, C, or C++** only (not Python).
| `c/` | `18-signals-shutdown`, `19-sockets-backpressure` |
| `cpp/` | `17-stop-token-shutdown`, `18-resilience` |
| `zig/` | `13-io-evented-shutdown`, `14-resilience` |
| `python/` | `16-observability`, `17-hypothesis-fuzz`, `18-config-flags`, `19-asyncio-shutdown` |
| `java/` | `16-resilience-bulkhead`, `17-transactions-migrations` |
| `kotlin/` | `15-flow-backpressure`, `16-resilience` |
| `rust/` | `19-otel-metrics`, `20-graceful-shutdown`, `21-config-flags` |
| `js/` | `20-node-shutdown`, `21-observability`, `22-config-flags` |
| `swift/` | `14-asyncsequence-cancel`, `15-resilience` |
| `dart/` | `19-observability` |

## Remaining (next wave — not blocking)

1. Capstones are still BRIEF-only (`projects/*/BRIEF.md`) — add starter harnesses when needed.
2. Real OpenTelemetry exporters / `cargo fuzz` / CI-as-lab workflows (current labs are in-process façades).
3. Authn/TLS pinning / secret-manager drills beyond path-jail + redact on thinner tracks.
4. `ds/19-concurrent-probabilistic`, Flutter crash/symbolication module, KMP depth.
5. Expand templated `LESSON.md` files on 2-lab tracks toward JS/Dart depth.

**Update 2026-12-01:** CRITICAL crypto ECC gap filled (`16`–`19` via `ring`). See [`TRACK_AUDIT.md`](./TRACK_AUDIT.md).
Missing `LEARN_THE_HARD_WAY.md` added for `js/`, `dart/`, `java/`, `kotlin/`.

**Update 2026-12-01 (mobile platforms):** New host-testable tracks `ios/` (Swift SPM, 16 modules)
and `android/` (Kotlin/`kotlinc`, 16 modules) — platform app engineering beside language tracks
`swift/` / `kotlin/` and cross-platform `flutter/`. No device/emulator required for `make test`.

**Update 2026-12-01 (full topic review):** See [`TOPIC_GAPS_REVIEW.md`](./TOPIC_GAPS_REVIEW.md).

**Update 2026-12-01 (remediation):** ASCII `## Diagram` on **all** LESSONs (no mermaid); FIDELITY banners
on sketches; deepened thin tracks; **6** capstone harnesses; Wave B last-mile modules; new tracks
`data/sql-rdbms`, `systems/containers-k8s`, `engineering/cicd-supply-chain`, `networks/webrtc`
(55 tracks total). Residuals: most capstones still BRIEF-only; façades still not live systems.

## Cross-cutting themes now covered

- Graceful shutdown / cancel / drain
- Observability façades (correlation + counters/spans)
- Resilience beyond retry (circuit breaker, bulkhead, token bucket, Flow backpressure)
- Config / feature flags (JS, Python, Rust)
- Property/fuzz mindset (Python)
- Sockets + backpressure (C)
- Ops scripting (Perl + Shell tracks)
- Native mobile platform engineering (iOS SPM + Android JVM host labs)
