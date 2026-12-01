# 01 — OCI image config sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable containers/Kubernetes **core** (no cluster / Docker daemon).
OCI / K8s / CRI are industry vocabulary only.

## Mental model

OCI images are content-addressed layer stacks plus a config blob (Entrypoint/Cmd/Env).

## Diagram

```text
  layer0 ──► layer1 ──► layer2   (diff digests)
       \        |         /
        \_______|________/
                ▼
         image config.json
         (Entrypoint/Cmd/Env/Workdir)
                ▼
         manifest digest (content address)
```

## Labs

- `01-01` — Layer digest (`lab_01_01_layer_digest`)
- `01-02` — Config JSON fields (`lab_01_02_config_json_fields`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** [OCI Image Spec](https://github.com/opencontainers/image-spec) — layers, config, digests
- See also track [REFERENCES.md](../REFERENCES.md)
