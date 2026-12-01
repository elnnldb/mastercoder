# 18 — Config & Feature Flags

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
env/file/flags ──▶ schema validate ──▶ typed Config
                              │
                         feature flags
                         on/off · rollout %
```

## Labs

- `lab_18_01_typed_env_schema` — Typed env schema, fail-fast on boot
- `lab_18_02_feature_flags` — Feature flag evaluation with targeting

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 18` or `pytest 18-config-flags/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Reading env lazily deep in handlers — fail in prod mid-request.
- Stringly-typed flags (`"true"` vs `"1"`) without a schema.
- Flags that default ON in prod accidentally.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
