# logging-lib

## Goal

Small structured logging library: levels, key=value fields, sink abstraction.

## Layout

```
projects/logging-lib/
  CMakeLists.txt  (or Makefile)
  include/mclog.h
  src/mclog.c
  tests/test_log.c
```

## Acceptance

- [ ] Levels: ERROR/WARN/INFO/DEBUG with compile-time or runtime filter
- [ ] Macro or function API that includes file/line
- [ ] Pluggable sink (memory buffer for tests)
- [ ] Never log secrets in examples; document redaction habit

## Non-goals

Async logging, network shippers.

## Depends

Modules 13, 17.
