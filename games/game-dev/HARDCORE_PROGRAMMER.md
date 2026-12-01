# Hardcore programmer alignment — Game development (engine core)

Not “follow a Unity tutorial.” **Own the engine core** — frame budgets, fixed
timestep, IEEE 754 math, scene graphs, ECS, systems, input, collision, Verlet,
animation FSMs, audio buses, asset IR, prefabs, snapshot netcode, behavior trees,
perf budgets, versioned saves, delivery flags.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Fixed timestep & spiral clamp | Full wgpu/Vulkan/Metal renderer |
| Vec/Mat + transform hierarchy | Shader authoring / GPU pipelines |
| ECS / systems / queries sketch | Full production ECS (Bevy/Flecs) |
| AABB + SAT sketches | Continuous collision / manifolds |
| Verlet + gravity | Full constraint solver / joints |
| Snapshot lerp netcode | Full rollback / interest management |
| Behavior-tree tick | Full planner / utility AI |
| Versioned binary saves | Cloud sync / anti-cheat |

## How the pieces fit

```
00 Mindset ──► 01 Fixed timestep ──► 02 Math ──► 03 Transforms
        │
        └──── 04 ECS ──► 05 Systems ──► 06 Input ──► 07 Collision ──► 08 Verlet
                              │
         09 Anim ──► 10 Audio ──► 11 Assets ──► 12 Prefabs ──► 13 Netcode
                              │
         14 BT AI ──► 15 Perf ──► 16 Save/migrate ──► 17 Build configs
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Realtime | 00, 01, 15 | Budget 16.67ms; accumulator + clamp |
| Math / space | 02, 03 | Normalize, multiply, parent world |
| Simulation | 04–08 | ECS query + AABB/SAT + Verlet |
| Content | 09–12 | FSM, ducking, magic→handle, spawn |
| Multiplayer / AI | 13–14 | Snapshot lerp; Sequence/Selector |
| Production | 16–17 | Versioned migrate; Dev/Profile/Release |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
