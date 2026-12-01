# 03 — Register snapshot IR

> **AUTHORIZED / DEFENSIVE TRIAGE ONLY** — no stealth attach, DRM cracks, or dump theft.

## Mental model

Host façades model debugger attach, dumps, and sanitizer/Valgrind reports.

## Diagram

```text
arch + pc/sp + gprs snapshot
diff changed regs
```

## Labs

- `03-01` / `03-02` — filled LTHW with failure modes

```bash
./scripts/run-lab.sh 03-01
```

## Common Mistakes

Attaching without authorization; sharing unredacted cores; ignoring definite leaks; trusting unsandboxed unwind of hostile cores.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and assertable gates before ship.

## Standards

- **PRIMARY:** Architecture register sets
- See [REFERENCES.md](../REFERENCES.md)
