# Game development — hardcore **engine core** (Rust)

Become expert at **game engine fundamentals** in Rust: realtime frame budgets,
fixed-timestep loops, vectors/matrices, transform hierarchies, ECS sketches,
systems/queries, input actions, AABB/SAT collision, Verlet physics, animation
FSMs, audio bus ducking, asset IR (glTF-minded), prefab spawn, netcode snapshot
interpolation, behavior trees, perf budgets, versioned saves, and build-config
feature flags — all **host-testable without GPU/window/full engine**.

> Real rendering (wgpu / Vulkan / Metal) is intentional later work — **not**
> required for these labs. Focus is simulation & engine **core**.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/games/game-dev
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Gamedev mindset](./00-gamedev-mindset/) | 16.67ms budget + realtime constraints |
| 01 | [Fixed timestep](./01-game-loop-fixed-timestep/) | Accumulator + spiral-of-death clamp |
| 02 | [Vectors / matrices](./02-math-vectors-matrices/) | Vec2/3, Mat3/4, normalize |
| 03 | [Transforms](./03-transforms-hierarchy/) | Local→world parent chain |
| 04 | [ECS sketch](./04-ecs-archetype-sketch/) | Entity id + sparse components |
| 05 | [Systems / queries](./05-components-systems-queries/) | Query filter + system order |
| 06 | [Input actions](./06-input-actions-mapping/) | Key → Action → pressed/just |
| 07 | [Collision](./07-collision-aabb-sat-sketch/) | AABB + SAT OBB sketch |
| 08 | [Verlet physics](./08-physics-integration-verlet/) | Integrate + gravity |
| 09 | [Anim FSM](./09-animation-state-machines/) | Clips + transitions |
| 10 | [Audio bus](./10-audio-bus-sketch/) | Gain + priority ducking |
| 11 | [Asset IR](./11-asset-pipeline-ir/) | Magic → AssetHandle |
| 12 | [Prefabs](./12-scene-prefab-spawn/) | Template → spawn entities |
| 13 | [Netcode](./13-netcode-snapshot-interp/) | Tick snapshots + lerp |
| 14 | [Behavior trees](./14-ai-behavior-tree-sketch/) | Sequence / selector |
| 15 | [Perf budgets](./15-perf-budgets-profiling-hooks/) | Frame timer + assert |
| 16 | [Save/load](./16-production-save-load-versioned/) | Versioned header + migrate |
| 17 | [Build configs](./17-delivery-build-configs/) | Dev/Profile/Release flags |

## Rules

- Rust only; domain track policy.
- Host tests only — no GPU/window required.
- Real algorithms in labs (dot, AABB, Verlet, BT tick).
- Complete reference labs — blank & rebuild yourself (LTHW).
