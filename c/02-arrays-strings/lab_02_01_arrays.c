/*
 * Lab 02-01 — Arrays & decay
 *
 * WHY: Passing arrays to functions loses size — experts pass length explicitly or use a struct wrapper.
 *
 * WORKED EXAMPLE: sum_array; average; reverse in place.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>

int sum_array(const int *a, size_t n) {
    int s = 0;
    for (size_t i = 0; i < n; i++) {
        s += a[i];
    }
    return s;
}

/* Average rounded toward zero; n must be > 0. */
int avg_array(const int *a, size_t n) {
    return sum_array(a, n) / (int)n;
}

void reverse_inplace(int *a, size_t n) {
    for (size_t i = 0; i + i < n; i++) {
        int tmp = a[i];
        a[i] = a[n - 1 - i];
        a[n - 1 - i] = tmp;
    }
}

/* Demonstrate decay: return sizeof pointer-sized value for a parameter. */
size_t param_sizeof_illusion(int a[10]) {
    /* Inside the function, a is int* — sizeof is pointer width, not 10*sizeof(int).
     * Cast silences -Wsizeof-array-argument while keeping the teaching point. */
    int *p = a;
    return sizeof p;
}

int main(void) {
    int xs[] = {1, 2, 3, 4};
    assert(sum_array(xs, 4) == 10);
    assert(avg_array(xs, 4) == 2);
    reverse_inplace(xs, 4);
    assert(xs[0] == 4 && xs[3] == 1);

    int ys[10];
    assert(param_sizeof_illusion(ys) == sizeof(int *));
    assert(sizeof ys == 10 * sizeof(int));

    puts("02-01 OK");
    return 0;
}
