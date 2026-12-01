/*
 * Lab 02-02 — AVCC-style length prefix
 *
 * WHY: Media pipeline literacy without requiring the ffmpeg binary for core labs.
 * WORKED EXAMPLE: Host-testable bitstream/container sketch in portable C11.
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 * OPTIONAL: If `ffprobe` is installed, compare probe fields with lab_16 summaries.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

/* AVCC/HVCC length-prefixed NAL: 4-byte BE length then payload. */
int parse_len_nal(const uint8_t *p, size_t n, size_t *nal_len, const uint8_t **nal) {
    if (n < 4) return -1;
    uint32_t L = ((uint32_t)p[0]<<24)|((uint32_t)p[1]<<16)|((uint32_t)p[2]<<8)|p[3];
    if (4 + L > n) return -1;
    if (nal_len) *nal_len = L;
    if (nal) *nal = p + 4;
    return 0;
}
int main(void) {
    uint8_t buf[] = {0x00,0x00,0x00,0x03, 0x65,0x88,0x80};
    size_t L=0; const uint8_t *nal=NULL;
    assert(parse_len_nal(buf, sizeof buf, &L, &nal) == 0);
    assert(L == 3 && nal[0] == 0x65);
    assert(parse_len_nal(buf, 5, &L, &nal) != 0); /* claims 3 but only 1 byte left */
    puts("02-02 OK");
    return 0;
}
