# 10 — Packing / obfuscation awareness

Incident responders meet “empty” import tables and high-entropy `.text` when malware or aggressive packers compress/encrypt payloads. These are **smells for triage**, not unpackers — mistaking a heuristic for proof wastes IR time or worse, triggers unsafe unpack attempts on production hosts.

## Mental model

Entropy ↑ suggests compressed/encrypted blobs. Few imports + high entropy ↑ packer/stub likelihood. Detection only — no unpacking recipes here.

## Diagram

```text
  Sample bytes ──► byte histogram ──► Shannon-ish entropy score
                                          │
                                          ├─ low  → normal code/data-ish
                                          └─ high → packed / encrypted smell

  Risk sketch:
    score = 0
    if import_count ≤ 2: score += 2
    else if import_count ≤ 5: score += 1
    if high_entropy: score += 2
    → triage priority, not a verdict

  [small IAT / stubs] + [high-entropy body] = classic packer façade
```

## Labs

- `10-01` — Entropy heuristic (`lab_10_01_entropy_heuristic.c`)
- `10-02` — Import-count + entropy risk (`lab_10_02_import_stub_heuristic.c`)

```bash
make lab ID=10-01
```

Use scores for prioritization. Never treat a threshold as proof of malice or as a green light to run the sample.

## Common mistakes

Calling high entropy “encrypted” with certainty; ignoring that media/resources are also high entropy; unpacking on a corporate endpoint; training only on PE and missing Mach-O/ELF stubs.

## Checkpoint

1. Why does high entropy suggest packing or encryption rather than ordinary source?
2. Why is a very low import count a packing smell when paired with a fat body?
3. What should a heuristic score *not* authorize you to do?
4. Give one benign reason a section might still look high-entropy.
5. How do `10-01` and `10-02` compose into a triage signal?

## Standards

- **PRIMARY:** Industry practice (awareness only)
- See also track [REFERENCES.md](../REFERENCES.md)
