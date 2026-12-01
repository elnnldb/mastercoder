# 22 — Env Schema & Feature Flags

`process.env.FOO` everywhere is how prod drifts. Parse a **schema** once into
typed config; gate rollouts with **flags** that default safe.

## Mental model

```
env map → parseEnv(schema) → { ok: true, value } | { ok: false, errors }
flags.isEnabled(name, default) → override ?? default
```

## Rules

- Fail fast at boot on missing/invalid required keys.
- Coerce types explicitly (port number, bool from "true"/"1").
- Feature flags: risky features default **off**.
- Inject env/maps in tests — never depend on the real process.env alone.


## Diagram

```text
env/file/flags ──▶ schema validate ──▶ typed Config
                              │
                         feature flags
                         on/off · rollout %
```

## Labs

- `22-01` — Env schema parser
- `22-02` — Feature flags

## Checkpoint

1. What should happen if PORT is `"nope"`?
2. Why is the default for a new flag usually false?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
