# MasterCoder — track audit (38 tracks)

Review date: 2026-12-01. Companion to [`GAPS_REVIEW.md`](./GAPS_REVIEW.md).

## CRITICAL — crypto ECC

**Was:** applied-crypto track stopped at KMS envelope (00–15); **no production ECC**
(ECDSA / Ed25519 / X25519) despite being the usual signature + ECDH path.

**Now filled:** `crypto/16-ecdsa-p256`, `17-ed25519`, `18-x25519-ecdh`, `19-ecc-threat-model`
— complete labs + `#[cfg(test)]`, correct-use via `ring` only (no DIY curve math).

## Per-track status

| Track | Status |
|-------|--------|
| `js/` | Strong LTHW spine (23 modules). **LTHW.md added.** Capstones BRIEF-only. |
| `rust/` | Deep language + production (22). LTHW present. Capstones BRIEF-only. |
| `ds/` | Full DSA Rust track (19). Many short templated LESSONs. Capstones BRIEF-only. |
| `dart/` | Deep Dart track (20). **LTHW.md added.** Capstones BRIEF-only. |
| `flutter/` | Deep UI/architecture (20). LTHW present. Capstones BRIEF-only. |
| `ios/` | Native iOS platform (16). Host SPM/`swift test`. Capstones BRIEF-only. |
| `android/` | Native Android platform (16). Host `kotlinc`/`make test`. Capstones BRIEF-only. |
| `c/` | Deep systems C (20). LTHW present. Some short LESSONs. Capstones BRIEF-only. |
| `cpp/` | Deep modern C++ (19). LTHW present. Capstones BRIEF-only. |
| `java/` | JVM → delivery (18). **LTHW.md added.** Capstones BRIEF-only. |
| `kotlin/` | Null → coroutines → delivery (17). **LTHW.md added.** Capstones BRIEF-only. |
| `python/` | Data model → async → ops (20). LTHW present. Capstones BRIEF-only. |
| `perl/` | Full ops/scripting track (15). LTHW present. Capstones BRIEF-only. |
| `shell/` | POSIX/Bash ops (14). LTHW present. Capstones BRIEF-only. |
| `zig/` | Comptime → resilience (15). LTHW present. Capstones BRIEF-only. |
| `swift/` | Optionals → concurrency (16). LTHW present. Capstones BRIEF-only. |
| `embedded/` | Host-sim HAL track (17). Short LESSONs common. Capstones BRIEF-only. |
| `wireless/` | NFC/BLE/Wi-Fi host-sim (14). Short LESSONs; several sketches. Capstones BRIEF-only. |
| `binary/` | Bits → formats → parsers (16). Short LESSONs; sketch modules. Capstones BRIEF-only. |
| `sysprog/` | Unix sysprog (17). Sketch-heavy reactor/IPC. Capstones BRIEF-only. |
| `crypto/` | **00–19 complete** (ECC CRITICAL filled). Rust/`ring`. Capstones BRIEF-only. |
| `data-systems/` | Messaging → HA (18). Sketch modules present. Capstones BRIEF-only. |
| `iot-ot/` | Edge/OT (18). Several sketches. Capstones BRIEF-only. |
| `security/` | Defensive controls (18). Some sketches. Capstones BRIEF-only. |
| `secure-sdlc/` | **NEW** AppSec Secure SDLC lifecycle/gates (17 modules, Rust). Capstones BRIEF-only. Overlaps `security/` as process vs controls. |
| `appsec-assessment/` | **NEW** Authorized assessment methodology (16 modules, Rust): RoE gate → PTES-like phases → fixture recon → OWASP/findings → CVSS/report/retest/metrics. Capstones BRIEF-only. Companion to `secure-sdlc/` + `security/`. |
| `data-formats/` | Streams → ASN.1 (17+). Sketch modules. Capstones BRIEF-only. |
| `schema-codegen/` | **NEW** Schema → codegen (16 modules, Rust): IR pipeline → ASN.1-like AST → type map → encoding-aware IR → Rust/Java emit → Emitter trait → constraints/goldens/CLI/oracle/defensive caps/SDK layout. Capstones BRIEF-only. Companion to `data-formats/`. |
| `networking/` | Packets → PCAP (17). Short LESSONs; sketches. Capstones BRIEF-only. |
| `re-debug/` | Debug + educational RE (16). Short LESSONs; sketches. Capstones BRIEF-only. |
| `se-arch/` | ADRs → platforms (16). Some sketches. Capstones BRIEF-only. |
| `compute/` | Mem/IO/CPU/GPU sims (16). Some sketches. Capstones BRIEF-only. |
| `protocols/` | App-layer frames (16). Short LESSONs; sketch modules. Capstones BRIEF-only. |
| `sdk-libraries/` | **NEW** SDK & library engineering (17 modules, Rust): library mindset → API surface → SemVer detector → errors/builders → HTTP SDK → OpenAPI IR → FFI/wrappers → docs/features → contracts → SBOM/publish. Capstones BRIEF-only. Companion to `schema-codegen/` + `se-arch/`. |
| `assembly/` | **NEW** AArch64 assembly (16 modules, C + `.S`): mindset → mov/add/cmp → AAPCS64 → frames → ldr/str → loops → bits → leaf/nonleaf → x86 mental decode → inline asm → NEON → nm → otool parse → canary awareness → ABI → lib delivery. `make test` on darwin arm64. Capstones BRIEF-only. |
| `compression/` | **NEW** Data compression (16 modules, Rust): mindset → RLE → Huffman → canonical → LZ77/LZSS → DEFLATE blocks (RFC 1951) → zlib (RFC 1950) → gzip (RFC 1952) → dict → CRC → streaming → sniff → goldens → bomb caps → codec API. Capstones BRIEF-only. |
| `ffmpeg/` | **NEW** FFmpeg / media pipeline (17 modules, C11): mindset → FourCC → NAL framing → MPEG-TS → ISO BMFF → AVCC/HVCC → ADTS → PTS/DTS → BSF → transcode → libav map → filters → hwaccel → goldens → partial → parser DoS caps → CLI/probe parity. Host `make test` **without** ffmpeg binary. Capstones BRIEF-only. |
| `malware-analysis/` | **NEW** Defensive malware analysis / IR (16 modules, Rust): ethics → ext vs content → magic → polyglot → PE/ELF triage → PDF/OLE heuristics → entropy/strings → YARA-like → hashes → telemetry → findings → detection map → IR handoff. **No malware / exploits / samples.** Capstones BRIEF-only. |
| `ios/` | Native iOS platform (16). SPM host tests; no device. Capstones BRIEF-only. |
| `android/` | Native Android platform (16). kotlinc host tests; no SDK/emulator. Capstones BRIEF-only. |

## Standards / RFC coverage (2026-12-01)

- **38/38** tracks have `REFERENCES.md` (module → RFC/ISO/NIST/OASIS/spec).
- Hub index: [`STANDARDS_INDEX.md`](./STANDARDS_INDEX.md). Each track `LESSON.md` includes a `## Standards` PRIMARY cite (includes `assembly/` + `compression/` + `ffmpeg/` + `malware-analysis/`).

## Remaining next-wave gaps

1. **Templated / short `LESSON.md`** — deepen on 2-lab / C-domain tracks (`binary`, `networking`, `protocols`, `re-debug`, `wireless`, `embedded`, `ds`, parts of `c`) toward JS/Dart depth.
2. **Capstones BRIEF-only** — all tracks: `projects/*/BRIEF.md` without starter harnesses.
3. **Sketches** — intentional teaching façades (`*-sketch*`, host-sim, toy parsers). Keep labeled; promote selected ones when needed (TLS pinning, real OTel exporters, fuzz CI, KMP depth, Flutter crash/symbolication).
4. **Ops façades vs real exporters** — observability / fuzz / secret-manager labs remain in-process on thinner tracks (see `GAPS_REVIEW.md`).

## Verify

```bash
cd mastercoder/crypto && cargo test --workspace --lib
cd mastercoder/secure-sdlc && cargo test --workspace --lib
cd mastercoder/appsec-assessment && cargo test --workspace --lib
cd mastercoder/schema-codegen && cargo test --workspace --lib
cd mastercoder/sdk-libraries && cargo test --workspace --lib
cd mastercoder/assembly && make test
cd mastercoder/compression && cargo test --workspace --lib
cd mastercoder/ffmpeg && make test
cd mastercoder/malware-analysis && cargo test --workspace --lib
cd mastercoder/ios && make test
cd mastercoder/android && make test
```
