# 06 — Payment intent states

## Mental model

allowed transitions: requires_payment → authorized → captured.

## Diagram

```text
state machine
```

## Labs

- `06-01` / `06-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 06-01
```

## Common Mistakes

Happy-path-only logic; unbounded input; confusing façade with live systems.

## Checkpoint

1. What invariant does this module teach?
2. What must fail closed?
3. How does it connect to the next module?
4. What production gate would you add?

## Production depth

Ship with named failure modes, caps/assert gates, and measurable signals — not demo-only paths.

## Standards

- **PRIMARY:** Payment intent lifecycle (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
