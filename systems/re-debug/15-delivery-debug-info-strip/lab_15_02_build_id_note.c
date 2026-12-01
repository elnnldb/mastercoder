/*
 * Lab 15-02 — Build-id note parse
 *
 * WHY: Match crash to exact binary via build-id bytes.
 *
 * WORKED EXAMPLE: Parse a synthetic GNU build-id note desc.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int parse_build_id(const uint8_t *p, size_t n, uint8_t *out, size_t outn, size_t *got) {
    /* toy: [len:u8][bytes...] */
    if (n < 1) return -1;
    size_t len = p[0];
    if (1 + len > n || len > outn) return -1;
    memcpy(out, p + 1, len);
    *got = len;
    return 0;
}

int main(void) {
    uint8_t note[] = {4, 0xde, 0xad, 0xbe, 0xef};
    uint8_t id[8];
    size_t got = 0;
    assert(parse_build_id(note, sizeof note, id, sizeof id, &got) == 0);
    assert(got == 4 && id[0] == 0xde && id[3] == 0xef);
    puts("15-02 OK");
    return 0;
}
