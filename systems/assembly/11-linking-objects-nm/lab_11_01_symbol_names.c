/*
 * Lab 11-01 — Global vs local symbols; Darwin underscore
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

uint64_t asm_public_add(uint64_t a, uint64_t b);

/* Teaching: on Darwin, C symbol foo ↔ asm _foo */
int darwin_asm_name(const char *c_name, char *out, size_t n) {
    if (!c_name || !out || n < 2) return -1;
    if (snprintf(out, n, "_%s", c_name) >= (int)n) return -1;
    return 0;
}

int main(void) {
    assert(asm_public_add(2, 40) == 42);
    char buf[64];
    assert(darwin_asm_name("asm_public_add", buf, sizeof buf) == 0);
    assert(strcmp(buf, "_asm_public_add") == 0);
    puts("11-01 OK");
    return 0;
}
