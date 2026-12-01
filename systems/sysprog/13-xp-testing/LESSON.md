# 13 — XP & testing

## Mental model

```
Table-driven contracts; subprocess harnesses for fork/exec behavior.
```

## Rules that matter

1. Tests are the spec.
2. Don't weaken asserts to go green.
3. Isolate side effects (temp dirs, sockets).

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

- `13-01` — Table-driven codes
- `13-02` — Subprocess harness

```bash
make lab ID=13-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why table-driven?
2. How test signals?
3. Flaky vs deterministic?

## Standards

- **PRIMARY:** Industry practice (sysprog test doubles)
- See also track [REFERENCES.md](../REFERENCES.md)
