cmake_minimum_required(VERSION 3.16)
project(mclab_sketch C)

add_library(mclab_sketch src/lib.c)
target_include_directories(mclab_sketch PUBLIC include)
target_compile_features(mclab_sketch PUBLIC c_std_11)

add_executable(mclab_sketch_app src/main.c)
target_link_libraries(mclab_sketch_app PRIVATE mclab_sketch)

enable_testing()
add_executable(mclab_sketch_test tests/test_lib.c)
target_link_libraries(mclab_sketch_test PRIVATE mclab_sketch)
add_test(NAME sketch_test COMMAND mclab_sketch_test)
