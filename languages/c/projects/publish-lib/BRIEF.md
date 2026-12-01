# publish-lib

## Goal

Installable C library: versioned public header, stable ABI surface, pkg-config or
CMake package config sketch.

## Layout

```
projects/publish-lib/
  CMakeLists.txt
  include/mclib/mclib.h
  include/mclib/version.h
  src/mclib.c
  cmake/mclibConfig.cmake.in
  tests/test_api.c
```

## Acceptance

- [ ] Semantic version macros; `mclib_version_string()`
- [ ] Opaque type in public header; internals private
- [ ] `install(TARGETS … PUBLIC_HEADER …)` works (or documented Makefile install)
- [ ] Test links only against public headers

## Non-goals

Publishing to a real package registry.

## Depends

Modules 15, 17.
