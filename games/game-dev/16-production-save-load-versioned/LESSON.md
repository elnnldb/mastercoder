# 16 — Production save/load versioned

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Versioned binary/header + migrate (serde-free).

## Diagram

```text
  MAJOR.MINOR.PATCH
       │
       ├── MAJOR: breaking
       ├── MINOR: additive compat
       └── PATCH: fix compat

  public surface ⊆ semver contract
```

## Labs

- `16-01` — Versioned binary header (`lab_16_01_versioned_header`)
- `16-02` — Save migrate (`lab_16_02_migrate`)

```bash
make lab 16-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Industry save-format versioning practice
- See also track [REFERENCES.md](../REFERENCES.md)
