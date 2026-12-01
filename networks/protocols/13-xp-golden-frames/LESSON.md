# 13 — XP golden frames

Parsers that only “look right” on happy paths ship length bugs; golden HTTP request vectors catch regressions, and deliberate length mutations must fail closed. Without goldens, a one-line framing change silently accepts smuggled or truncated messages.

## Mental model

Keep **immutable golden frames** that must parse. Mutate length (or a critical octet) and assert **reject** — that is the regression harness for framing.

## Diagram

```text
  Repo fixture                        Parser under test
    │                                    │
    │  golden HTTP request bytes         │
    │───────────────────────────────────►│  MUST accept
    │                                    │
    │  same bytes, length field +1/-1    │
    │───────────────────────────────────►│  MUST reject

  Workflow:
    capture / craft golden → assert round-trip / fields
    mutate length / CRLF / critical header → assert fail-closed
    keep goldens in VCS; never “fix” them silently
```

## Labs

- `13-01` — Golden HTTP request (`lab_13_01_golden_http_request.c`)
- `13-02` — Mutate length reject (`lab_13_02_mutate_length_reject.c`)

```bash
make lab ID=13-01
```

## Common Mistakes

Editing goldens to match buggy parsers; only testing accept paths; mutating unrelated bytes and calling it a length test.

## Checkpoint

1. Why keep golden vectors in version control next to the parser?
2. What should mutation of a length field do to the parse result?
3. How do goldens differ from ad-hoc printf debugging?
4. When is updating a golden legitimate vs papering over a regression?

## Standards

- **PRIMARY:** Industry practice (golden frame vectors)
- See also track [REFERENCES.md](../REFERENCES.md)
