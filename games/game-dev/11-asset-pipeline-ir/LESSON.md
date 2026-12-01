# 11 — Asset pipeline IR

Host-testable engine **core** (no GPU/window). Real rendering (wgpu/Vulkan/Metal) is out of scope for labs.

## Mental model

Load bytes → validate magic → AssetHandle.

## Diagram

```text
  writer ──► pipe/FIFO buffer ──► reader
                 │ capacity / blocking
```

## Labs

- `11-01` — Magic-byte validate (`lab_11_01_magic_validate`)
- `11-02` — AssetHandle registry (`lab_11_02_asset_handle`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** glTF 2.0 (Khronos) as industry asset IR
- See also track [REFERENCES.md](../REFERENCES.md)
