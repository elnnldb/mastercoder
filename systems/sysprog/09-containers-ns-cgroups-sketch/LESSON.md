# 09 — Namespaces / cgroups sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
Namespaces isolate views; cgroups limit resources. Parse configs; don't fake a runtime.
```

## Rules that matter

1. Know which ns types exist (pid, net, mnt, user…).
2. cgroup v2 is a tree of controllers.
3. On macOS, treat as conceptual + parsers.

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

- `09-01` — cgroup-ish parse
- `09-02` — ns type map

```bash
make lab ID=09-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. pid vs net namespace?
2. cgroup v1 vs v2?
3. What can you test without root?

## Standards

- **PRIMARY:** Linux namespaces/cgroups; OCI Runtime Spec
- See also track [REFERENCES.md](../REFERENCES.md)
