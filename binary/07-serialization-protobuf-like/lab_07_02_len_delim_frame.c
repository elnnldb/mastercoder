/*
 * Lab 07-02 — Length-delimited framing
 *
 * WHY: field = (tag<<3)|2 + varint(len) + bytes.
 *
 * WORKED EXAMPLE: encode string field 1.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

size_t encode_string_field(uint32_t field, const char *s, uint8_t *out, size_t max) {
    size_t sl = strlen(s);
    uint8_t tmp[16];
    size_t tn = 0;
    uint32_t key = (field << 3) | 2;
    tn += /* reuse tiny */ 0;
    size_t i = 0;
    /* key varint (small) */
    out[i++] = (uint8_t)key;
    if (sl >= 0x80 || i + 1 + sl > max) return 0;
    out[i++] = (uint8_t)sl;
    memcpy(out + i, s, sl);
    (void)tmp; (void)tn;
    return i + sl;
}

int decode_string_field(const uint8_t *p, size_t n, uint32_t expect_field, char *out, size_t out_max) {
    if (n < 2) return -1;
    uint32_t key = p[0];
    if ((key >> 3) != expect_field || (key & 7) != 2) return -1;
    uint8_t len = p[1];
    if (2u + len > n || len + 1 > out_max) return -1;
    memcpy(out, p + 2, len);
    out[len] = 0;
    return (int)len;
}

int main(void) {
    uint8_t buf[32];
    size_t n = encode_string_field(1, "hi", buf, sizeof buf);
    assert(n == 4);
    char s[8];
    assert(decode_string_field(buf, n, 1, s, sizeof s) == 2);
    assert(strcmp(s, "hi") == 0);
    puts("07-02 OK");
    return 0;
}
