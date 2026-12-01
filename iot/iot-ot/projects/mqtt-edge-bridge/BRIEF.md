# mqtt-edge-bridge

## Goal

Fake MQTT broker + edge buffer + topic allowlist

## Layout

```
projects/mqtt-edge-bridge/
  README.md   # your notes
  src/        # your code
  tests/      # pytest
```

## Acceptance

- [ ] Uses in-process fakes only (no cloud deps)
- [ ] Tests green under `pytest`
- [ ] You can teach the failure modes

## Non-goals

Production vendor SDKs, real plant connectivity, offensive ICS tooling.

## Depends

Modules 02, 03, 11.
