# MasterCoder

Multi-language **hardcore programmer** tracks — language mastery, algorithms, frameworks, production patterns, security, and delivery.

**Policy:** Language-specific tracks use that language. **Domain** tracks (architecture, security, networking, protocols, etc.) use **Rust, C, or C++** only — not Python.

| Track | Path | Impl | Focus |
|-------|------|------|--------|
| JavaScript / TypeScript / React | [`js/`](./js/) | JS/TS | Language + React + production |
| Rust | [`rust/`](./rust/) | Rust | Ownership → async → crates |
| Data structures & algorithms | [`ds/`](./ds/) | Rust | Complexity → graphs → DP |
| Dart | [`dart/`](./dart/) | Dart | Null safety → isolates → packages |
| Flutter | [`flutter/`](./flutter/) | Dart | Widgets → architecture → plugins |
| iOS (native platform) | [`ios/`](./ios/) | Swift | Lifecycle → nav → net → push → App Store |
| Android (native platform) | [`android/`](./android/) | Kotlin | Lifecycle → Compose state → Play delivery |
| C | [`c/`](./c/) | C | Pointers → UB → libraries |
| C++ | [`cpp/`](./cpp/) | C++ | RAII → templates → STL |
| Java | [`java/`](./java/) | Java | JVM → concurrency → delivery |
| Kotlin | [`kotlin/`](./kotlin/) | Kotlin | Null safety → coroutines → Gradle |
| Python | [`python/`](./python/) | Python | Data model → async → packaging |
| Perl | [`perl/`](./perl/) | Perl | Context → regex → CPAN → taint |
| Shell (Bash/POSIX) | [`shell/`](./shell/) | Bash | Quoting → pipelines → ops → safe find |
| Zig | [`zig/`](./zig/) | Zig | Comptime → allocators → build |
| Swift | [`swift/`](./swift/) | Swift | Optionals → concurrency → SPM |
| Embedded | [`embedded/`](./embedded/) | C | MMIO → IRQ → OTA → host-sim HAL |
| Wireless (NFC/BLE/Wi-Fi) | [`wireless/`](./wireless/) | C | RF → NFC/SE → BLE → 802.11 → coex |
| Binary | [`binary/`](./binary/) | C | Bitwise → ELF/PE/Mach-O → parsers |
| Unix system programming | [`sysprog/`](./sysprog/) | C | fork → IPC → portable reactor |
| Applied cryptography | [`crypto/`](./crypto/) | Rust | Correct-use: KDF → AEAD → ECC (`ring`) → keys → KMS |
| Data systems | [`data-systems/`](./data-systems/) | Rust | Messaging → cache → vectors → HA |
| IoT + OT | [`iot-ot/`](./iot-ot/) | Rust | MQTT/edge → PLC/Modbus → safety → fleet |
| Security (defensive) | [`security/`](./security/) | Rust | Threat model → SDL → auth → privacy → IR |
| Secure SDLC (AppSec lifecycle) | [`secure-sdlc/`](./secure-sdlc/) | Rust | Requirements → gates → CI → attestation → vuln SLA |
| AppSec assessment (authorized) | [`appsec-assessment/`](./appsec-assessment/) | Rust | RoE → PTES phases → OWASP map → report → retest |
| Data formats | [`data-formats/`](./data-formats/) | Rust | Streams → JSON → protobuf → ASN.1 |
| Schema codegen | [`schema-codegen/`](./schema-codegen/) | Rust | ASN.1/schemas → IR → Rust/Java emit |
| Networking | [`networking/`](./networking/) | C | Packets → routing → PCAP → defensive |
| RE & debug | [`re-debug/`](./re-debug/) | C | Debugger model → toy RE → safe scope |
| SE / Architecture | [`se-arch/`](./se-arch/) | Rust | ADRs → hexagonal/DDD → SRE → platforms |
| Compute (mem/IO/CPU/GPU) | [`compute/`](./compute/) | C | Latency → caches → SIMD → GPU host sims |
| Protocols (app-layer) | [`protocols/`](./protocols/) | C | HTTP/WS/MQTT/SIP/SSH → golden frames |
| SDK / Libraries | [`sdk-libraries/`](./sdk-libraries/) | Rust | API surface → SemVer → HTTP SDK → FFI → publish |
| Assembly (AArch64) | [`assembly/`](./assembly/) | C + `.S` | Registers → AAPCS64 → NEON → ABI delivery (darwin arm64) |
| Compression | [`compression/`](./compression/) | Rust | RLE → Huffman → LZ → DEFLATE/zlib/gzip (RFC 1950–1952) |
| FFmpeg / media pipeline | [`ffmpeg/`](./ffmpeg/) | C | Containers → NAL/BMFF → PTS/DTS → filters → parser caps (no ffmpeg binary required) |
| Malware analysis (defensive) | [`malware-analysis/`](./malware-analysis/) | Rust | Safe handling → magic/PE/ELF triage → YARA-like → IR handoff (no malware) |

## Quick start

```bash
# Language tracks
cd js && npm test
cd rust && cargo test --workspace
cd ds && cargo test --workspace
cd c && make test
cd cpp && make test
cd java && ./scripts/run-lab.sh 00-01
cd kotlin && ./scripts/run-lab.sh 00-01
cd python && python3 -m pytest
cd perl && make test
cd shell && make test    # Bash 4+ (brew install bash on macOS)
cd zig && zig test 00-basics-comptime/lab_00_01_*.zig
cd swift && swift test
cd dart && dart test
cd flutter && flutter test
cd ios && make test          # SPM; no device
cd android && make test      # kotlinc; no emulator

# Domain tracks (Rust / C)
cd embedded && make test
cd wireless && make test
cd binary && make test
cd sysprog && make test
cd crypto && cargo test --workspace --lib
cd data-systems && cargo test --workspace --lib
cd iot-ot && cargo test --workspace --lib
cd networking && make test
cd re-debug && make test
cd se-arch && cargo test --workspace --lib
cd compute && make test
cd protocols && make test
cd security && cargo test --workspace --lib
cd secure-sdlc && cargo test --workspace --lib
cd appsec-assessment && cargo test --workspace --lib
cd data-formats && cargo test --workspace --lib
cd schema-codegen && cargo test --workspace --lib
cd sdk-libraries && cargo test --workspace --lib
cd assembly && make test                 # darwin arm64; C harness + .S
cd compression && cargo test --workspace --lib
cd ffmpeg && make test
cd malware-analysis && cargo test --workspace --lib
```

Each folder is self-contained — see its `START_HERE.md`.

Standards & RFCs (all tracks — IETF / ISO / NIST / OASIS / language specs): [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md). Each track also has `REFERENCES.md`; every `LESSON.md` cites a PRIMARY standard.

Gap review: [`GAPS_REVIEW.md`](./GAPS_REVIEW.md). Track audit: [`TRACK_AUDIT.md`](./TRACK_AUDIT.md).
