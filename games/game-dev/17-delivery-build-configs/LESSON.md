# 17 — Delivery build configs

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

FeatureFlags for Dev/Profile/Release.

## Diagram

```text
  input
       │
       ▼
  update / physics
       │
       ▼
  render
```

## Labs

- `17-01` — FeatureFlags (`lab_17_01_feature_flags`)
- `17-02` — Dev/Profile/Release (`lab_17_02_build_profiles`)

```bash
make lab 17-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Industry build-config / feature-flag practice
- See also track [REFERENCES.md](../REFERENCES.md)
