# Standards & references — Game development (engine core)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-gamedev-mindset` | Glenn Fiedler **Fix Your Timestep!**; realtime frame-budget practice | 16.67ms @ 60 Hz |
| `01-game-loop-fixed-timestep` | **Glenn Fiedler — Fix Your Timestep!** | Accumulator + spiral clamp |
| `02-math-vectors-matrices` | **IEEE Std 754** | Vec/Mat; normalize |
| `03-transforms-hierarchy` | **glTF 2.0** node transforms (Khronos) | Local→world chain |
| `04-ecs-archetype-sketch` | Data-Oriented Design (**Mike Acton**); Unity DOTS concepts (high-level) | Entity + sparse store |
| `05-components-systems-queries` | DOD / ECS industry practice | Query mask + system order |
| `06-input-actions-mapping` | Industry input-action mapping | Raw → Action → edges |
| `07-collision-aabb-sat-sketch` | Computational geometry practice; IEEE 754 | AABB + SAT OBB |
| `08-physics-integration-verlet` | Verlet integration practice; IEEE 754 | Positions + gravity |
| `09-animation-state-machines` | **glTF 2.0** animation overview (Khronos) | Clips + FSM |
| `10-audio-bus-sketch` | Industry audio-bus / ducking | Gain + priority |
| `11-asset-pipeline-ir` | **glTF 2.0 (Khronos)** as industry asset IR | Magic → handle |
| `12-scene-prefab-spawn` | glTF 2.0 scenes/nodes; prefab practice | Template → spawn |
| `13-netcode-snapshot-interp` | Valve Source netcode / snapshot interpolation (industry); **RFC 3550** timing analogy | Tick + lerp |
| `14-ai-behavior-tree-sketch` | Behavior-tree industry practice | Sequence / Selector |
| `15-perf-budgets-profiling-hooks` | Realtime budget practice; Fix Your Timestep! | Timer + assert |
| `16-production-save-load-versioned` | Industry save-format versioning | Header + migrate |
| `17-delivery-build-configs` | Industry build-config / feature flags | Dev/Profile/Release |

Primary anchors:

- **Glenn Fiedler — [Fix Your Timestep!](https://gafferongames.com/post/fix_your_timestep/)**
- **[IEEE Std 754](https://standards.ieee.org/ieee/754/6210/)** floating-point
- **[glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)** (Khronos) — asset IR industry
- **ECS / Data-Oriented Design** — Mike Acton (CppCon); Unity DOTS concepts at high level
- **Optional:** Valve Source multiplayer networking / snapshot interpolation (high-level)
- **Optional timing analogy:** [RFC 3550](https://www.rfc-editor.org/rfc/rfc3550) (RTP) — jitter/timing vocabulary, not a game-netcode spec
