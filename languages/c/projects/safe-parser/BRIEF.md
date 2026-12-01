# safe-parser

## Goal

Parse a length-prefixed binary frame from untrusted bytes without overflow.

## Layout

```
projects/safe-parser/
  Makefile
  include/frame.h
  src/frame.c
  tests/test_frame.c
```

## Acceptance

- [ ] Frame: `[u32be length][payload]` with max length cap
- [ ] Reject truncated / oversize / malformed input with error codes
- [ ] No `memcpy` past buffer end; fuzz with crafted lengths
- [ ] Table-driven tests for edge sizes (0, max, max+1, truncated)

## Non-goals

Full protocol stack, allocation of unbounded payloads.

## Depends

Modules 02, 09, 16.
