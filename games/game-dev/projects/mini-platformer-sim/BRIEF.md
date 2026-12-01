# mini-platformer-sim

## Goal

Fixed-timestep platformer sim: input → Verlet/AABB

## Run

```bash
cd projects/mini-platformer-sim
cargo test
```

Host-only (no GPU/window).

## Acceptance

- [x] Tests with `cargo test`
- [x] Fixed timestep with spiral clamp
- [x] Action mapping drives horizontal move + jump
- [x] AABB ground collision resolves penetration
- [x] Host-only (no GPU/window)

## Depends

Modules 01, 06, 07, 08.
