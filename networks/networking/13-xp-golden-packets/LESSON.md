# 13 — XP golden packets

Parsers that only “look right” in happy paths ship length bugs — golden vectors and deliberate mutations catch truncations before they hit production captures.

## Mental model

- Golden cases: known bytes → known fields (table-driven asserts).
- Mutation cases: flip a length/claim → expect **reject**.
- XP habit: fixtures first, then blind re-implementation after green.

## Diagram

```text
  cases[] = {
    { bytes: valid UDP 8 B,  expect OK  + fields },
    { bytes: truncated,      expect FAIL },
  }

  for case in cases:
    parse(case.bytes)  ?==  case.expect

  Mutation:
  IPv4 total_len = 40 but buffer = 20  ──► reject
```

## Labs

- `lab_13_01_golden_udp_frame.c` — table-driven UDP golden checks
- `lab_13_02_mutate_length_check.c` — overstated IPv4 length must fail

```bash
make lab ID=13-01
```

## Do This

Keep fixtures and expectations side-by-side. Add one more mutation (e.g. `len < 8` UDP) after the labs are green.

## Common Mistakes

- Only testing the success path.
- Trusting header length without comparing to `n`.
- Editing fixtures without updating expected fields.

## Checkpoint

1. Why use golden vectors instead of ad-hoc prints?
2. Why mutate lengths on purpose?
3. What should happen when IPv4 `total_len` exceeds the buffer?
4. How do table-driven cases improve regression signal?
5. What XP step follows after all greens?

## Standards

- **PRIMARY:** Industry practice (golden / differential packet tests)
- See also track [REFERENCES.md](../REFERENCES.md)
