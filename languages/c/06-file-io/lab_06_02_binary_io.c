/*
 * Lab 06-02 — Binary I/O
 *
 * WHY: Endianness and exact byte counts matter for binary formats — never treat them as text.
 *
 * WORKED EXAMPLE: write_u32le / read_u32le round-trip.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static const char *PATH = ".lab_bin/lab_06_02_tmp.bin";

int write_u32le(FILE *f, uint32_t v) {
    unsigned char b[4] = {
        (unsigned char)(v & 0xffu),
        (unsigned char)((v >> 8) & 0xffu),
        (unsigned char)((v >> 16) & 0xffu),
        (unsigned char)((v >> 24) & 0xffu),
    };
    return fwrite(b, 1, 4, f) == 4 ? 0 : -1;
}

int read_u32le(FILE *f, uint32_t *out) {
    unsigned char b[4];
    if (fread(b, 1, 4, f) != 4) {
        return -1;
    }
    *out = (uint32_t)b[0] | ((uint32_t)b[1] << 8) | ((uint32_t)b[2] << 16) |
           ((uint32_t)b[3] << 24);
    return 0;
}

int main(void) {
    system("mkdir -p .lab_bin");
    FILE *f = fopen(PATH, "wb");
    assert(f);
    assert(write_u32le(f, 0x04030201u) == 0);
    assert(write_u32le(f, 0xffffffffu) == 0);
    fclose(f);

    f = fopen(PATH, "rb");
    assert(f);
    uint32_t a = 0, b = 0;
    assert(read_u32le(f, &a) == 0);
    assert(read_u32le(f, &b) == 0);
    fclose(f);
    assert(a == 0x04030201u);
    assert(b == 0xffffffffu);

    puts("06-02 OK");
    return 0;
}
