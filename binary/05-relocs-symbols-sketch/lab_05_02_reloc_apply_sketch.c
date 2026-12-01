/*
 * Lab 05-02 — Reloc apply sketch
 *
 * WHY: Relocations patch places — ABS64 sketch: *slot = S + A.
 *
 * WORKED EXAMPLE: apply one reloc.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

uint64_t load_le64(const uint8_t *p) {
    uint64_t v = 0;
    for (int i = 0; i < 8; i++) v |= (uint64_t)p[i] << (8 * i);
    return v;
}
void store_le64(uint8_t *p, uint64_t v) {
    for (int i = 0; i < 8; i++) p[i] = (uint8_t)(v >> (8 * i));
}

void apply_abs64(uint8_t *image, uint64_t offset, uint64_t S, int64_t A) {
    uint8_t *slot = image + offset;
    store_le64(slot, (uint64_t)((int64_t)S + A));
}

int main(void) {
    uint8_t img[32]; memset(img, 0, sizeof img);
    apply_abs64(img, 8, 0x1000, 0x20);
    assert(load_le64(img + 8) == 0x1020);
    puts("05-02 OK");
    return 0;
}
