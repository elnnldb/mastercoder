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
| Zig | [`zig/`](./zig/) | Comptime → allocators → build |
| Swift | [`swift/`](./swift/) | Optionals → concurrency → SPM |

## Quick start

```bash
cd js && npm test
cd rust && cargo test --workspace
cd ds && cargo test --workspace
cd c && make test
cd cpp && make test
cd java && ./scripts/run-lab.sh 00-01
cd kotlin && ./scripts/run-lab.sh 00-01
cd python && python3 -m pytest
cd zig && zig test 00-basics-comptime/lab_00_01_*.zig   # needs zig
cd swift && swift test
cd dart && dart test    # per module as documented
cd flutter && flutter test
```

Each language folder is self-contained. See that folder’s `START_HERE.md`.
