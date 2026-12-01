# 01 — Game loop / fixed timestep

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

A fixed timestep keeps simulation deterministic: physics and gameplay tick at a constant `dt` while rendering may run at a different rate. Without an accumulator, variable frame times make collisions and AI jitter; without a spiral clamp, a hitch can force endless catch-up ticks and freeze the game.

## Mental model

Accumulator loop with spiral-of-death clamp.

## Diagram

```text
  wall clock ──► frame_dt
                    │
                    ▼
           ┌─ accumulator += frame_dt
           │
           │   while accumulator >= FIXED_DT:
           │       simulate(FIXED_DT)
           │       accumulator -= FIXED_DT
           │       steps++
           │       if steps >= MAX_STEPS:   ◄── spiral clamp
           │           accumulator = 0      ◄── drop leftover
           │           break
           │
           └─► render(alpha = accumulator / FIXED_DT)
```

## Labs

- `01-01` — Fixed-timestep accumulator (`lab_01_01_accumulator`)
- `01-02` — Spiral-of-death clamp (`lab_01_02_spiral_clamp`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Glenn Fiedler — Fix Your Timestep!
- See also track [REFERENCES.md](../REFERENCES.md)
