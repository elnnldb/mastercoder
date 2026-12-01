# 12 — Security / memory safety (detection)

Unbounded `memcpy` and smashed stack frames still dominate C CVE lists. This module models **detection**: flag risky call patterns and canary mismatches — not writing exploits. In prod, failing closed on a bad canary is the difference between a crash dump and remote code execution.

## Mental model

Overflow risk ≈ copy without a destination capacity story. Canaries = epilogue check that locals did not clobber a sentinel before return.

## Diagram

```text
  Call IR sketch:
    { fn, has_dst_cap, uses_raw_memcpy }
         │
         ▼
    risk = uses_raw_memcpy && !has_dst_cap

  Frame sketch:
    ┌──────────────┐
    │ locals[8]    │  ← overflow writes downward/upward per ABI
    ├──────────────┤
    │ canary       │  ← must equal expected at epilogue
    └──────────────┘
         │
         ▼
    epilogue_ok: canary == expected  else abort path
```

## Labs

- `12-01` — Overflow pattern detect (`lab_12_01_overflow_detect.c`)
- `12-02` — Canary check sketch (`lab_12_02_canary_check_sketch.c`)

```bash
make lab ID=12-01
```

Detection and modeling only. Prefer bounded APIs and explicit capacities in real code.

## Common mistakes

Treating a canary as encryption; logging canary values; “fixing” overflow by enlarging buffers without fixing the copy; practicing exploit payloads (out of scope — refuse).

## Checkpoint

1. What makes a `memcpy`-like call risky in the lab model?
2. What should happen on canary mismatch at epilogue?
3. Why is `has_dst_cap` part of the risk predicate, not just the function name?
4. How does a canary differ from ASLR in what class of bug it catches?
5. Why are these labs framed as detection rather than exploitation practice?

## Standards

- **PRIMARY:** CERT C / ISO/IEC 9899 (secure coding hygiene)
- See also track [REFERENCES.md](../REFERENCES.md)
