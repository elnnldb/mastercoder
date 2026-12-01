# 10 — Observability


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
Measure self: rusage, getpid; Linux /proc; macOS sysctl/libproc alternatives.
```

## Rules that matter

1. Don't assume /proc exists.
2. Prefer portable APIs first.
3. Sampling must not crash production.

## Diagram

```text
  user request
       │
       ▼
  syscall
       │
       ▼
  kernel resource
```

## Labs

- `10-01` — rusage stats
- `10-02` — Portable process info

```bash
make lab ID=10-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What does ru_maxrss mean on Darwin?
2. Alternative to /proc/self/status?
3. Cardinality of labels?

## Standards

- **PRIMARY:** Linux proc(5); industry observability practice
- See also track [REFERENCES.md](../REFERENCES.md)
