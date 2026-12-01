# 00 — Thread-safety mindset

## Mental model

Host façades model production algorithms and policy gates — not raw UB exploits.

## Diagram

```text
data race vs race condition → hazard class
```

## Labs

- `00-01` / `00-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Happy-path stubs; unbounded growth; missing fail-closed paths; ignoring alignment; silent OOM; lock-order inversions; unstructured task spawn.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes, caps, and assertable gates before ship.

## Standards

- **PRIMARY:** Rust Fearlessly Concurrent; data race definitions
- See also track [REFERENCES.md](../REFERENCES.md)
