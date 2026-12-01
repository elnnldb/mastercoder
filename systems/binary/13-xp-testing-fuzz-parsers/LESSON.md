# 13 — XP testing / fuzz parsers

Parser bugs escape unit tests that only assert the happy path. Table-driven cases and a mutation harness that **must not crash** catch length lies before they hit prod — where one bad length turns into a crash loop across every node ingesting the format.

## Mental model

Golden tables encode (input → expect). A fuzz harness feeds mutants and demands only documented error codes — never UB, never abort from the parser itself.

## Diagram

```text
  Table-driven:
  cases[] = { {bytes, n, ok}, … }
  for each: assert(parse(bytes,n) == ok)

  Harness sketch:
  base ──► mutate(byte i, salt) ──► parse_hdr
                                    │
                                    ├─ return 0  (accept)
                                    └─ return -1 (reject)
                                    never: crash / assert inside parser

  parse_hdr: need n≥2; len = LE u16; require 2+len == n
```

## Labs

- `13-01` — Table-driven TLV-ish cases (`lab_13_01_table_driven_parser.c`)
- `13-02` — Mutation fuzz harness sketch (`lab_13_02_fuzz_harness_sketch.c`)

```bash
make lab ID=13-01
```

Add failing cases to the table when you find bugs. Harness asserts `r == 0 || r == -1` only.

## Common mistakes

Only testing valid inputs; letting the parser `abort()` on bad data; mutating without keeping a base oracle; conflating “rejected” with “crashed.”

## Checkpoint

1. Why do tables beat ad-hoc one-off asserts for parsers?
2. How must a harness ensure the parser “does not crash”?
3. What does `parse_hdr` require about `2 + len` vs `n`?
4. When you find a bug with a mutant, what do you add back to `13-01`?
5. Why is returning `-1` preferable to undefined behavior on truncated input?

## Standards

- **PRIMARY:** Industry practice (fuzz / golden parser tests)
- See also track [REFERENCES.md](../REFERENCES.md)
