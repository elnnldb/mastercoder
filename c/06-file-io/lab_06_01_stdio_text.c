/*
 * Lab 06-01 — Text stdio R/W
 *
 * WHY: Partial writes and missing fclose checks lose data silently in production.
 *
 * WORKED EXAMPLE: write_lines / read_all_text round-trip.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const char *PATH = ".lab_bin/lab_06_01_tmp.txt";

int write_lines(const char *path, const char *const *lines, size_t n) {
    FILE *f = fopen(path, "w");
    if (!f) {
        return -1;
    }
    for (size_t i = 0; i < n; i++) {
        if (fprintf(f, "%s\n", lines[i]) < 0) {
            fclose(f);
            return -1;
        }
    }
    if (fclose(f) != 0) {
        return -1;
    }
    return 0;
}

/* Read entire file into malloc'd buffer; *out_len excludes NUL. Caller frees. */
char *read_all_text(const char *path, size_t *out_len) {
    FILE *f = fopen(path, "r");
    if (!f) {
        return NULL;
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        return NULL;
    }
    long sz = ftell(f);
    if (sz < 0) {
        fclose(f);
        return NULL;
    }
    rewind(f);
    char *buf = malloc((size_t)sz + 1);
    if (!buf) {
        fclose(f);
        return NULL;
    }
    size_t n = fread(buf, 1, (size_t)sz, f);
    fclose(f);
    buf[n] = '\0';
    if (out_len) {
        *out_len = n;
    }
    return buf;
}

int main(void) {
    system("mkdir -p .lab_bin");
    const char *lines[] = {"alpha", "beta"};
    assert(write_lines(PATH, lines, 2) == 0);

    size_t len = 0;
    char *t = read_all_text(PATH, &len);
    assert(t);
    assert(strstr(t, "alpha") && strstr(t, "beta"));
    free(t);

    puts("06-01 OK");
    return 0;
}
