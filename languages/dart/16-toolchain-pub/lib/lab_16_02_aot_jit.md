# Lab 16-02 — AOT vs JIT decisions

1. Fill the table: iterate locally | ship CLI | long-running server | short Lambda-style — JIT or AOT?
2. What does `dart compile exe` optimize for?
3. How do isolates + AOT interact for cold start?

Write short bullets. Mark TRACK when done.

## Answers

1. Decision table (hardcore defaults):
   - **Iterate locally:** JIT (`dart run`) — fast edit/reload, rich asserts, no compile tax.
   - **Ship CLI:** AOT (`dart compile exe`) — predictable startup, single binary, no SDK on PATH.
   - **Long-running server:** Usually AOT snapshot / exe for deploy; JIT ok in controlled hosts where warm time dwarfs startup.
   - **Short Lambda-style:** AOT — cold start dominates; JIT warmup taxes every invocation.

2. `dart compile exe` optimizes for **ahead-of-time native machine code**: smaller deploy surface (no need for a full Dart VM on the box), faster cold start vs JIT warmup, and tree-shaken production binaries. Tradeoff: longer build, less dynamic flexibility than the VM.

3. Isolates + AOT: each isolate still needs its own heap/event loop; AOT helps **cold start of the process** and of workers spawned from an AOT binary, but spawn cost remains. Prefer `Isolate.run` for bounded CPU bursts; do not spawn unbounded isolates hoping AOT erases startup — measure, then pool.
