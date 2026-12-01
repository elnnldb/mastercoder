# 10 — BPF filter sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Uncompiled, ad-hoc filters in hot paths burn CPU and still miss packets — production capture/load-shedding needs a small compiled predicate you can run safely over buffers.

## Mental model

- Compile once: turn a predicate AST into a tiny program / decision table.
- Run many times: evaluate against packet bytes without reparsing strings.
- This is a **host façade**, not cBPF/eBPF bytecode or `bpf(2)` loading.

## Diagram

```text
  "udp and port 53"
        │
        ▼ compile
  [ pred ops / immediates ]
        │
        ▼ run(buf, n)
     accept / reject

  Sketch loop:
  for each packet:
    if filter_run(prog, pkt) → keep
    else → drop from view
```

## Labs

- `lab_10_01_pred_compile.c` — compile a simple predicate structure
- `lab_10_02_filter_run.c` — evaluate compiled filter on a buffer

```bash
make lab ID=10-01
```

## Explanation

- Compilation front-loads validation (ranges, required offsets).
- Runtime stays branch-light and allocation-free in the sketch.
- Kernel eBPF verifier/maps are out of scope — don’t pretend API parity.

## Common Mistakes

- Re-parsing filter strings per packet.
- Assuming sketch opcodes match classic BPF instruction encoding.
- Filtering after expensive decode you could have skipped.

## Checkpoint

1. Why compile predicates instead of interpreting strings each packet?
2. How does this sketch differ from kernel BPF/eBPF?
3. What should `filter_run` return for a too-short buffer?
4. Where would you place the filter relative to full protocol parse?
5. What production risk remains if the filter logic is wrong but fast?

## Standards

- **PRIMARY:** BSD Packet Filter; Linux bpf(2)/eBPF (kernel docs)
- See also track [REFERENCES.md](../REFERENCES.md)
