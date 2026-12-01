# 02 — Math: vectors & matrices

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Vec2/Vec3, Mat3/Mat4 multiply, normalize (IEEE 754).

## Diagram

```text
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `02-01` — Vec2/Vec3 ops + normalize (`lab_02_01_vec_ops`)
- `02-02` — Mat3/Mat4 multiply (`lab_02_02_mat_multiply`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** IEEE Std 754 floating-point
- See also track [REFERENCES.md](../REFERENCES.md)
