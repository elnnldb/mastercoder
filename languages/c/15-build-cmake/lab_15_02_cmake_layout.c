/*
 * Lab 15-02 — Multi-file layout sketch (single TU)
 *
 * WHY: Separate library API from main — CMake targets mirror this split (see cmake-sketch/).
 *
 * WORKED EXAMPLE: lib_add used by app_main_logic; mirrors include/ vs src/.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* --- pretend this is include/mathx.h + src/mathx.c --- */
static int mathx_add(int a, int b) { return a + b; }
static int mathx_mul(int a, int b) { return a * b; }

/* --- pretend this is src/app.c --- */
static int app_compute(int x, int y) {
    return mathx_mul(mathx_add(x, y), 2);
}

int main(void) {
    assert(mathx_add(2, 3) == 5);
    assert(app_compute(2, 3) == 10);
    /* Real split: see 15-build-cmake/cmake-sketch/ for CMakeLists.txt */
    puts("15-02 OK");
    return 0;
}
