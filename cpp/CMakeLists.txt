cmake_minimum_required(VERSION 3.16)
project(mastercoder_cpp LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

enable_testing()

set(MC_INCLUDE "${CMAKE_CURRENT_SOURCE_DIR}/include" CACHE PATH "MasterCoder test headers")

add_compile_options(-Wall -Wextra -Wpedantic)

set(MC_MODULES
  00-value-semantics
  01-raii-ownership
  02-oop-virtual
  03-templates
  04-stl
  05-smart-pointers
  06-exceptions
  07-concurrency
  08-move-semantics
  09-architecture-solid
  10-design-patterns
  11-ranges-fp
  12-xp-testing
  13-production-issues
  14-cmake-toolchain
  15-security
  16-library-delivery
  17-stop-token-shutdown
  18-resilience
)

foreach(mod ${MC_MODULES})
  add_subdirectory(${mod})
endforeach()
