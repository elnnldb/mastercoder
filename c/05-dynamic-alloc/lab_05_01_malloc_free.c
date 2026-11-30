/*
 * Lab 05-01 — malloc / free ownership
 *
 * WHY: Leaks and double-frees dominate production C incidents — ownership must be explicit.
 *
 * WORKED EXAMPLE: dup_string; make_int_array; free paths.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

char *dup_string(const char *s) {
    size_t n = strlen(s);
    char *p = malloc(n + 1);
    if (!p) {
        return NULL;
    }
    memcpy(p, s, n + 1);
    return p; /* caller owns */
}

int *make_int_array(size_t n, int fill) {
    int *a = malloc(n * sizeof *a);
    if (!a) {
        return NULL;
    }
    for (size_t i = 0; i < n; i++) {
        a[i] = fill;
    }
    return a;
}

/* Free an array of heap strings and the array itself. */
void free_string_list(char **list, size_t n) {
    if (!list) {
        return;
    }
    for (size_t i = 0; i < n; i++) {
        free(list[i]);
    }
    free(list);
}

int main(void) {
    char *s = dup_string("hello");
    assert(s && strcmp(s, "hello") == 0);
    free(s);

    int *a = make_int_array(4, 7);
    assert(a && a[0] == 7 && a[3] == 7);
    free(a);

    char **list = malloc(2 * sizeof *list);
    assert(list);
    list[0] = dup_string("a");
    list[1] = dup_string("b");
    free_string_list(list, 2);

    puts("05-01 OK");
    return 0;
}
