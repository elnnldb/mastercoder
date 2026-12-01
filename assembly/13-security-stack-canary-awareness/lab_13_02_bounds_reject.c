/*
 * Lab 13-02 — Reject oversized copies before they reach the stack buffer
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

#define BUF_CAP 16

int safe_copy(char *dst, size_t dst_cap, const char *src, size_t n) {
    if (!dst || !src) return -1;
    if (n >= dst_cap) return -1; /* leave room for NUL */
    memcpy(dst, src, n);
    dst[n] = 0;
    return 0;
}

int main(void) {
    char buf[BUF_CAP];
    assert(safe_copy(buf, BUF_CAP, "hello", 5) == 0);
    assert(strcmp(buf, "hello") == 0);
    assert(safe_copy(buf, BUF_CAP, "0123456789abcdef", 16) != 0);
    assert(safe_copy(buf, BUF_CAP, "x", 1) == 0);
    puts("13-02 OK");
    return 0;
}
