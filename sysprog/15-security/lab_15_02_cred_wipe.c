/*
 * Lab 15-02 — credential wipe
 *
 * WHY: Secrets left in heap/stack get core-dumped or swapped. Wipe buffers
 * after use. Compilers may optimize memset away — use volatile or memset_s
 * patterns in real code; this lab demonstrates an explicit wipe helper.
 *
 * WORKED EXAMPLE: wipe password buffer; all bytes become 0.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

void secure_wipe(void *buf, size_t len) {
    volatile unsigned char *p = buf;
    while (len--) {
        *p++ = 0;
    }
}

int main(void) {
    char secret[16];
    memcpy(secret, "hunter2\0rest!!", 16);
    secure_wipe(secret, sizeof secret);
    for (size_t i = 0; i < sizeof secret; i++) assert(secret[i] == 0);
    puts("15-02 OK");
    return 0;
}
