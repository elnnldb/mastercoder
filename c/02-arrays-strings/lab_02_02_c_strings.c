/*
 * Lab 02-02 — C strings & buffers
 *
 * WHY: Strings without capacity tracking are how buffer overflows ship — length-aware helpers are non-negotiable.
 *
 * WORKED EXAMPLE: my_strlen; str_append within cap; starts_with.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

size_t my_strlen(const char *s) {
    size_t n = 0;
    while (s[n] != '\0') {
        n++;
    }
    return n;
}

/* Append src to dst; dst has capacity cap (including NUL). Return 0 or -1 if trunc needed. */
int str_append(char *dst, size_t cap, const char *src) {
    size_t dlen = my_strlen(dst);
    size_t slen = my_strlen(src);
    if (dlen + slen + 1 > cap) {
        return -1;
    }
    /* memcpy payload then explicit NUL — do not use unbounded strcat. */
    memcpy(dst + dlen, src, slen);
    dst[dlen + slen] = '\0';
    return 0;
}

int starts_with(const char *s, const char *prefix) {
    while (*prefix) {
        if (*s++ != *prefix++) {
            return 0;
        }
    }
    return 1;
}

int main(void) {
    assert(my_strlen("abcd") == 4);
    assert(my_strlen("") == 0);

    char buf[16] = "hi";
    assert(str_append(buf, sizeof buf, "!") == 0);
    assert(strcmp(buf, "hi!") == 0);
    assert(str_append(buf, 4, "too-long") == -1);

    assert(starts_with("hello", "he"));
    assert(!starts_with("hello", "hex"));

    puts("02-02 OK");
    return 0;
}
