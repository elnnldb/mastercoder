# publish-lib

## Goal

Installable C++ library with a locked public API and CMake package files.

## Layout

```
projects/publish-lib/
  CMakeLists.txt
  include/mylib/mylib.hpp
  src/mylib.cpp
  cmake/mylibConfig.cmake.in
  tests/api_test.cpp
```

## Acceptance

- [ ] Public headers under `include/mylib/` only
- [ ] `detail` / private headers not installed
- [ ] CMake `install` + `find_package` sketch documented
- [ ] Semver version macros; changelog note for a sample breaking change
- [ ] Tests link only the public target

## Non-goals

Actually publishing to a package registry.

## Depends

Modules 14, 16.
