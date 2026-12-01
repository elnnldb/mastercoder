# MasterCoder

Multi-language **hardcore programmer** tracks — language mastery, algorithms, frameworks, production patterns, security, and delivery.

| Track | Path | Focus |
|-------|------|--------|
| JavaScript / TypeScript / React | [`js/`](./js/) | Language + React + production |
| Rust | [`rust/`](./rust/) | Ownership → async → crates |
| Data structures & algorithms | [`ds/`](./ds/) | Complexity → graphs → DP |
| Dart | [`dart/`](./dart/) | Null safety → isolates → packages |
| Flutter | [`flutter/`](./flutter/) | Widgets → architecture → plugins |
| C | [`c/`](./c/) | Pointers → UB → libraries |
| C++ | [`cpp/`](./cpp/) | RAII → templates → STL |
| Java | [`java/`](./java/) | JVM → concurrency → delivery |
| Kotlin | [`kotlin/`](./kotlin/) | Null safety → coroutines → Gradle |
| Python | [`python/`](./python/) | Data model → async → packaging |
| Perl | [`perl/`](./perl/) | Context → regex → CPAN → taint |
| Shell (Bash/POSIX) | [`shell/`](./shell/) | Quoting → pipelines → ops → safe find |
| Zig | [`zig/`](./zig/) | Comptime → allocators → build |
| Swift | [`swift/`](./swift/) | Optionals → concurrency → SPM |
| Embedded C | [`embedded/`](./embedded/) | MMIO → IRQ → OTA → host-sim HAL |
| Wireless (NFC/BLE/Wi-Fi) | [`wireless/`](./wireless/) | RF → NFC/SE → BLE → 802.11 → coex |
| Binary formats | [`binary/`](./binary/) | Bits → ELF/PE/Mach-O → parsers → delivery |
| Unix system programming | [`sysprog/`](./sysprog/) | fork → IPC → portable reactor → security |
| Applied cryptography (Rust) | [`crypto/`](./crypto/) | Correct-use: KDF → AEAD → keys → KMS |
| Data systems | [`data-systems/`](./data-systems/) | Messaging → cache → vectors → HA → SLOs |
| IoT + OT | [`iot-ot/`](./iot-ot/) | MQTT/edge → PLC/Modbus sketches → safety → fleet |
| Security (defensive) | [`security/`](./security/) | Threat model → SDL → auth → TLS/ACL → privacy → IR → release |
| Data formats | [`data-formats/`](./data-formats/) | Streams → JSON → protobuf → ASN.1 → evolution → DoS limits |
| Networking | [`networking/`](./networking/) | Packets → routing → PCAP → defensive spoof detect |
| RE & debug | [`re-debug/`](./re-debug/) | Debugger model → backtrace → toy RE → safe scope |
| SE / Architecture | [`se-arch/`](./se-arch/) | Requirements → hexagonal/DDD → SRE → platforms |
| Compute (mem/IO/CPU/GPU) | [`compute/`](./compute/) | Latency → caches → arenas → SIMD → GPU host sims |

## Quick start

```bash
cd js && npm test
cd rust && cargo test --workspace
cd ds && cargo test --workspace
cd c && make test
cd embedded && make test
cd wireless && make test
cd binary && make test
cd sysprog && make test
cd crypto && cargo test --workspace   # or: make test
cd data-systems && make venv && make test
cd iot-ot && make venv && make test
cd networking && make test
cd re-debug && make test
cd se-arch && make venv && make test
cd compute && make venv && make test
cd security && make venv && make test
cd data-formats && cargo test --workspace
cd cpp && make test
cd java && ./scripts/run-lab.sh 00-01
cd kotlin && ./scripts/run-lab.sh 00-01
cd python && python3 -m pytest
cd perl && make test
cd shell && make test    # needs Bash 4+ (brew install bash on macOS)
cd zig && zig test 00-basics-comptime/lab_00_01_*.zig   # needs zig
cd swift && swift test
cd dart && dart test    # per module as documented
cd flutter && flutter test
```

Each language folder is self-contained. See that folder’s `START_HERE.md`.

Production / hard-way gap review (what was missing and what was filled): [`GAPS_REVIEW.md`](./GAPS_REVIEW.md).
