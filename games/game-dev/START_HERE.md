# Start here

Goal: **hardcore mastery** of **game engine core** — frame budgets, fixed
timestep, math, transforms, ECS, systems, input, collision, Verlet, animation
FSMs, audio buses, asset IR, prefabs, netcode interp, behavior trees, perf
budgets, versioned saves, and build configs — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without GPU/window**. Real rendering with
wgpu/Vulkan/Metal comes later — labs focus on simulation & engine core.

## Session 1

```bash
cd mastercoder/games/game-dev
make lab 00-01
# or: cargo test -p m00_gamedev_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-gamedev-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   mindset → fixed timestep → math → transforms
04–08   ECS → systems → input → collision → Verlet
09–13   anim → audio → assets → prefabs → netcode
14–17   BT AI → perf budgets → save migrate → build flags
projects/  proof
```

## Next action

Open `00-gamedev-mindset/src/lab_00_01_frame_budget.rs`, run `make lab 00-01`, blank and rebuild.
