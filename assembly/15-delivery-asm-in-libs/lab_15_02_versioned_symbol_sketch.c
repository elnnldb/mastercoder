/*
 * Lab 15-02 — Sketch of versioned symbol names for stable delivery
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

int format_versioned_sym(const char *base, int major, char *out, size_t n) {
    if (!base || !out || n < 4 || major < 1) return -1;
    if (snprintf(out, n, "%s_v%d", base, major) >= (int)n) return -1;
    return 0;
}

int main(void) {
    char buf[64];
    assert(format_versioned_sym("asm_lib_checksum32", 1, buf, sizeof buf) == 0);
    assert(strcmp(buf, "asm_lib_checksum32_v1") == 0);
    assert(format_versioned_sym("x", 0, buf, sizeof buf) != 0);
    puts("15-02 OK");
    return 0;
}
