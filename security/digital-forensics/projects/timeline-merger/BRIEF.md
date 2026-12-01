# timeline-merger

## Goal

Normalize MACB timestamps from multiple sources and merge into a sorted super-timeline.

## Ethics

Synthetic fixtures only. Authorized forensics / defense only — no live unauthorized acquisition.

## Layout

```
projects/timeline-merger/
  Cargo.toml
  src/
  tests/
  fixtures/   # labeled synthetic only
```

## Acceptance

- [ ] expands M/A/C/B into events
- [ ] sorted by ts / kind / path
- [ ] ethics notice in README
- [ ] tests pass on synthetic fixtures

## Depends

Module 08
